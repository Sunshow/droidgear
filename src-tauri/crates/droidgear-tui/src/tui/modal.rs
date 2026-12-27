use droidgear_core::claude;

use super::*;

pub(super) fn handle_modal_key(app: &mut app::App, code: KeyCode, modal: app::Modal) {
    match modal {
        app::Modal::Confirm { action, .. } => match code {
            KeyCode::Char('y') | KeyCode::Enter => {
                app.modal = None;
                if let Err(e) = run_confirm_action(app, action) {
                    app.set_toast(e.to_string(), true);
                } else {
                    refresh_screen_data(app);
                }
            }
            KeyCode::Char('n') | KeyCode::Esc => {
                app.modal = None;
            }
            _ => {}
        },
        app::Modal::Input {
            title,
            mut value,
            mut cursor,
            is_secret,
            action,
        } => {
            let value_len = value.chars().count();
            cursor = cursor.min(value_len);

            match code {
                KeyCode::Esc => app.modal = None,
                KeyCode::Enter => {
                    // Values rejected here keep the dialog open so they can be
                    // corrected without retyping everything.
                    if let Some(message) = super::keys_dsh::dsh_input_action_error(&action, &value)
                    {
                        app.set_toast(message, true);
                        return;
                    }
                    app.modal = None;
                    if let Err(e) = run_input_action(app, action, value) {
                        app.set_toast(e.to_string(), true);
                    } else {
                        refresh_screen_data(app);
                    }
                }

                // Cursor movement
                KeyCode::Left => {
                    cursor = cursor.saturating_sub(1);
                    app.modal = Some(app::Modal::Input {
                        title,
                        value,
                        cursor,
                        is_secret,
                        action,
                    });
                }
                KeyCode::Right => {
                    cursor = cursor.saturating_add(1).min(value_len);
                    app.modal = Some(app::Modal::Input {
                        title,
                        value,
                        cursor,
                        is_secret,
                        action,
                    });
                }
                KeyCode::Home => {
                    cursor = 0;
                    app.modal = Some(app::Modal::Input {
                        title,
                        value,
                        cursor,
                        is_secret,
                        action,
                    });
                }
                KeyCode::End => {
                    cursor = value_len;
                    app.modal = Some(app::Modal::Input {
                        title,
                        value,
                        cursor,
                        is_secret,
                        action,
                    });
                }

                // Editing
                KeyCode::Backspace if cursor > 0 => {
                    remove_char_at(&mut value, cursor.saturating_sub(1));
                    cursor = cursor.saturating_sub(1);
                    app.modal = Some(app::Modal::Input {
                        title,
                        value,
                        cursor,
                        is_secret,
                        action,
                    });
                }
                KeyCode::Delete if cursor < value_len => {
                    remove_char_at(&mut value, cursor);
                    app.modal = Some(app::Modal::Input {
                        title,
                        value,
                        cursor,
                        is_secret,
                        action,
                    });
                }
                KeyCode::Char(c) if !c.is_control() => {
                    // Default: insert mode (non-destructive).
                    insert_char_at(&mut value, cursor, c);
                    cursor = cursor.saturating_add(1);
                    app.modal = Some(app::Modal::Input {
                        title,
                        value,
                        cursor,
                        is_secret,
                        action,
                    });
                }

                _ => {}
            }
        }
        app::Modal::Select {
            title,
            options,
            mut index,
            action,
        } => match code {
            KeyCode::Esc => {
                app.modal_filter.clear();
                app.modal = None;
            }
            KeyCode::Enter => {
                let selected = options.get(index).cloned();
                app.modal_filter.clear();
                app.modal = None;
                if let Err(e) = run_select_action(app, action, index, selected) {
                    app.set_toast(e.to_string(), true);
                } else {
                    refresh_screen_data(app);
                }
            }
            KeyCode::Char(c)
                if matches!(&action, app::SelectAction::GoToNav) && !c.is_control() =>
            {
                // Type-to-filter for the module picker: rebuild the option
                // list from the filter. GoToNav resolves by label, so the
                // filtered index stays consistent.
                app.modal_filter.push(c);
                let filter = app.modal_filter.clone();
                let filtered: Vec<String> = app::App::nav_targets()
                    .iter()
                    .map(|(label, _)| label.clone())
                    .filter(|label| label.contains(&filter))
                    .collect();
                app.modal = Some(app::Modal::Select {
                    title,
                    options: filtered,
                    index: 0,
                    action,
                });
            }
            KeyCode::Backspace if matches!(&action, app::SelectAction::GoToNav) => {
                app.modal_filter.pop();
                let filter = app.modal_filter.clone();
                let filtered: Vec<String> = app::App::nav_targets()
                    .iter()
                    .map(|(label, _)| label.clone())
                    .filter(|label| label.contains(&filter))
                    .collect();
                app.modal = Some(app::Modal::Select {
                    title,
                    options: filtered,
                    index: 0,
                    action,
                });
            }
            KeyCode::Up => {
                index = index.saturating_sub(1);
                app.modal = Some(app::Modal::Select {
                    title,
                    options,
                    index,
                    action,
                });
            }
            KeyCode::Down => {
                index = index.saturating_add(1);
                if !options.is_empty() {
                    index = index.min(options.len().saturating_sub(1));
                } else {
                    index = 0;
                }
                app.modal = Some(app::Modal::Select {
                    title,
                    options,
                    index,
                    action,
                });
            }
            _ => {}
        },
        app::Modal::MultiSelect {
            title,
            options,
            mut selected,
            mut index,
            action,
        } => match code {
            KeyCode::Esc | KeyCode::Char('q') => {
                app.modal = None;
            }
            KeyCode::Down => {
                index = index.saturating_add(1).min(options.len().saturating_sub(1));
                app.modal = Some(app::Modal::MultiSelect {
                    title,
                    options,
                    selected,
                    index,
                    action,
                });
            }
            KeyCode::Up => {
                index = index.saturating_sub(1);
                app.modal = Some(app::Modal::MultiSelect {
                    title,
                    options,
                    selected,
                    index,
                    action,
                });
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                if index < selected.len() {
                    selected[index] = !selected[index];
                }
                // Sync selection to app state
                app.pending_multi_selected = Some(selected.clone());
                app.modal = Some(app::Modal::MultiSelect {
                    title,
                    options,
                    selected,
                    index,
                    action,
                });
            }
            KeyCode::Char('a') => {
                selected.fill(true);
                app.pending_multi_selected = Some(selected.clone());
                app.modal = Some(app::Modal::MultiSelect {
                    title,
                    options,
                    selected,
                    index,
                    action,
                });
            }
            KeyCode::Char('x') => {
                selected.fill(false);
                app.pending_multi_selected = Some(selected.clone());
                app.modal = Some(app::Modal::MultiSelect {
                    title,
                    options,
                    selected,
                    index,
                    action,
                });
            }
            KeyCode::Tab | KeyCode::Char('c') => {
                // Sync final selection to app state and confirm
                app.pending_multi_selected = Some(selected);
                app.modal = None;
                if let Err(e) = run_select_action(app, action, index, None) {
                    app.set_toast(e.to_string(), true);
                } else {
                    refresh_screen_data(app);
                }
            }
            _ => {}
        },
    }
}

pub(super) fn run_select_action(
    app: &mut app::App,
    action: app::SelectAction,
    index: usize,
    selected: Option<String>,
) -> anyhow::Result<()> {
    match action {
        app::SelectAction::CopilotImportChannel {
            profile_id,
            channels,
        } => {
            if let Some(channel) = channels.get(index).filter(|_| selected.is_some()) {
                super::copilot_import::select_channel(app, profile_id, channel.clone())?;
            }
            Ok(())
        }
        app::SelectAction::CopilotImportToken {
            profile_id,
            channel,
            tokens,
        } => {
            if let Some(token) = tokens.get(index).filter(|_| selected.is_some()) {
                super::copilot_import::select_token(app, profile_id, channel, token.clone())?;
            }
            Ok(())
        }
        app::SelectAction::CopilotImportProtocol {
            profile_id,
            mut selection,
        } => {
            selection.provider = match selected.as_deref() {
                Some("OpenAI") => Some(droidgear_core::factory_settings::Provider::Openai),
                Some("Anthropic") => Some(droidgear_core::factory_settings::Provider::Anthropic),
                _ => return Ok(()),
            };
            super::copilot_import::fetch_models(app, profile_id, selection)
        }
        app::SelectAction::CopilotImportModel {
            profile_id,
            mut selection,
            models,
        } => {
            if let Some(model) = models.get(index).filter(|_| selected.is_some()) {
                selection.model = model.id.clone();
                super::copilot_import::save_import(app, &profile_id, selection)?;
            }
            Ok(())
        }
        app::SelectAction::GoToNav => {
            // Resolve by label: with the type-to-filter the selected index
            // indexes the filtered list, but labels are globally unique.
            let Some(label) = selected else {
                return Ok(());
            };
            if let Some((_, screen)) = app::App::nav_targets().iter().find(|(l, _)| *l == label) {
                app.nav_index = app.ordered_group_of_screen(*screen).unwrap_or(0);
                app.screen = *screen;
                app.clear_toast();
                refresh_screen_data(app);
            }
            Ok(())
        }
        app::SelectAction::ClaudeSettingsSetModel { field_index } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            if !matches!(field_index, 2 | 4) || selected.trim().is_empty() {
                return Ok(());
            }
            let Some(ref mut json) = app.claude_detail_json else {
                return Ok(());
            };
            let obj = json.as_object_mut().unwrap();
            let env = obj
                .entry("env".to_string())
                .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
            if let Some(env_obj) = env.as_object_mut() {
                if field_index == 2 {
                    let was_mirroring = env_obj
                        .get("ANTHROPIC_MODEL")
                        .and_then(|value| value.as_str())
                        .zip(
                            env_obj
                                .get("ANTHROPIC_DEFAULT_HAIKU_MODEL")
                                .and_then(|value| value.as_str()),
                        )
                        .is_some_and(|(main, small)| !main.is_empty() && main == small);
                    env_obj.insert(
                        "ANTHROPIC_MODEL".to_string(),
                        serde_json::Value::String(selected.clone()),
                    );
                    if was_mirroring {
                        env_obj.insert(
                            "ANTHROPIC_DEFAULT_HAIKU_MODEL".to_string(),
                            serde_json::Value::String(selected),
                        );
                    }
                } else {
                    env_obj.insert(
                        "ANTHROPIC_DEFAULT_HAIKU_MODEL".to_string(),
                        serde_json::Value::String(selected),
                    );
                }
            }
            app.claude_detail_dirty = true;
            app.set_toast("Model selected — press s to save", false);
            Ok(())
        }
        app::SelectAction::ClaudeSettingsSetReasoningEffort => {
            let Some(ref mut json) = app.claude_detail_json else {
                return Ok(());
            };
            let Some(obj) = json.as_object_mut() else {
                return Ok(());
            };
            let effort = match selected.as_deref() {
                Some("low") => Some(claude::ClaudeReasoningEffort::Low),
                Some("medium") => Some(claude::ClaudeReasoningEffort::Medium),
                Some("high") => Some(claude::ClaudeReasoningEffort::High),
                Some("xhigh") => Some(claude::ClaudeReasoningEffort::Xhigh),
                Some("max") => Some(claude::ClaudeReasoningEffort::Max),
                _ => None,
            };
            claude::set_claude_reasoning_effort(obj, None, effort);
            app.claude_detail_dirty = true;
            Ok(())
        }
        app::SelectAction::ClaudeSettingsSetThinkingMode => {
            let Some(ref mut json) = app.claude_detail_json else {
                return Ok(());
            };
            let obj = json.as_object_mut().unwrap();
            match selected.as_deref() {
                Some("inherit") | None => {
                    obj.remove("alwaysThinkingEnabled");
                    let env = obj
                        .entry("env".to_string())
                        .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
                    if let Some(env_obj) = env.as_object_mut() {
                        env_obj.remove("CLAUDE_CODE_DISABLE_THINKING");
                    }
                }
                Some("on") => {
                    obj.insert(
                        "alwaysThinkingEnabled".to_string(),
                        serde_json::Value::Bool(true),
                    );
                    let env = obj
                        .entry("env".to_string())
                        .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
                    if let Some(env_obj) = env.as_object_mut() {
                        env_obj.remove("CLAUDE_CODE_DISABLE_THINKING");
                    }
                }
                Some("off") => {
                    obj.insert(
                        "alwaysThinkingEnabled".to_string(),
                        serde_json::Value::Bool(false),
                    );
                    let env = obj
                        .entry("env".to_string())
                        .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
                    if let Some(env_obj) = env.as_object_mut() {
                        env_obj.insert(
                            "CLAUDE_CODE_DISABLE_THINKING".to_string(),
                            serde_json::Value::String("1".to_string()),
                        );
                    }
                }
                _ => {}
            }
            app.claude_detail_dirty = true;
            Ok(())
        }
        app::SelectAction::ClaudeSettingsSetPermissionsDefaultMode => {
            let Some(ref mut json) = app.claude_detail_json else {
                return Ok(());
            };
            let obj = json.as_object_mut().unwrap();
            let permissions = obj
                .entry("permissions".to_string())
                .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
            if let Some(perm_obj) = permissions.as_object_mut() {
                match selected.as_deref() {
                    Some("(unset)") | None => {
                        perm_obj.remove("defaultMode");
                    }
                    Some(value) => {
                        perm_obj.insert(
                            "defaultMode".to_string(),
                            serde_json::Value::String(value.to_string()),
                        );
                    }
                }
            }
            app.claude_detail_dirty = true;
            Ok(())
        }
        app::SelectAction::ClaudeSettingsSetDisableBypass => {
            let Some(ref mut json) = app.claude_detail_json else {
                return Ok(());
            };
            let obj = json.as_object_mut().unwrap();
            match selected.as_deref() {
                Some("(unset)") | None => {
                    obj.remove("disableBypassPermissionsMode");
                }
                Some("disable") => {
                    obj.insert(
                        "disableBypassPermissionsMode".to_string(),
                        serde_json::Value::String("disable".to_string()),
                    );
                }
                _ => {}
            }
            app.claude_detail_dirty = true;
            Ok(())
        }
        app::SelectAction::ClaudeSettingsImportChannel => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let channel = app
                .channels
                .iter()
                .find(|c| format!("{} ({})", c.name, c.base_url) == selected)
                .cloned();
            let Some(channel) = channel else {
                app.set_toast("Channel not found", true);
                return Ok(());
            };
            if super::keys_channels::channel_type_uses_api_key(&channel.channel_type) {
                let api_key = droidgear_core::channel::get_channel_api_key_for_home(
                    &app.home_dir,
                    &channel.id,
                )
                .map_err(anyhow::Error::msg)?;
                match api_key {
                    Some(key) if !key.trim().is_empty() => {
                        claude_import_fetch_models(app, &channel, key.trim());
                    }
                    _ => {
                        app.modal = Some(app::Modal::Input {
                            title: format!("API key for '{}'", channel.name),
                            value: String::new(),
                            cursor: usize::MAX,
                            is_secret: true,
                            action: app::InputAction::ClaudeSettingsImportApiKey {
                                channel_id: channel.id.clone(),
                            },
                        });
                    }
                }
            } else {
                let credentials = droidgear_core::channel::get_channel_credentials_for_home(
                    &app.home_dir,
                    &channel.id,
                )
                .map_err(anyhow::Error::msg)?;
                let Some((username, password)) = credentials else {
                    app.set_toast(
                        format!("No credentials configured for '{}'", channel.name),
                        true,
                    );
                    return Ok(());
                };
                let tokens = droidgear_core::channel::fetch_channel_tokens_blocking(
                    channel.channel_type.clone(),
                    &channel.base_url,
                    &username,
                    &password,
                )
                .map_err(anyhow::Error::msg)?;
                if tokens.is_empty() {
                    app.set_toast(format!("No tokens available on '{}'", channel.name), true);
                    return Ok(());
                }
                app.modal = Some(app::Modal::Select {
                    title: format!("Select Token ({})", channel.name),
                    options: tokens
                        .iter()
                        .map(|t| format!("{} ({})", t.name, t.key))
                        .collect(),
                    index: 0,
                    action: app::SelectAction::ClaudeSettingsImportToken,
                });
            }
            Ok(())
        }
        app::SelectAction::ClaudeSettingsImportToken => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let Some(channel) = app
                .channels
                .iter()
                .find(|c| c.enabled && selected.starts_with(&format!("{} (", c.name)))
                .cloned()
            else {
                app.set_toast("Channel not found", true);
                return Ok(());
            };
            // Token lines are "name (key)"; extract the key.
            let api_key = selected
                .rsplit_once('(')
                .and_then(|(_, rest)| rest.strip_suffix(')'))
                .unwrap_or("")
                .trim()
                .to_string();
            if api_key.is_empty() {
                app.set_toast("Invalid token selection", true);
                return Ok(());
            }
            claude_import_fetch_models(app, &channel, &api_key);
            Ok(())
        }
        app::SelectAction::ClaudeSettingsImportModel => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let base_url = app
                .claude_import_pending_base_url
                .take()
                .unwrap_or_default();
            let api_key = app.claude_import_pending_api_key.take().unwrap_or_default();
            app.claude_import_pending_platform = None;
            if base_url.is_empty() || api_key.is_empty() {
                app.set_toast("Import state missing", true);
                return Ok(());
            }
            let Some(ref mut json) = app.claude_detail_json else {
                return Ok(());
            };
            let obj = json.as_object_mut().unwrap();
            let env = obj
                .entry("env".to_string())
                .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
            if let Some(env_obj) = env.as_object_mut() {
                let was_mirroring = env_obj
                    .get("ANTHROPIC_MODEL")
                    .and_then(|value| value.as_str())
                    .zip(
                        env_obj
                            .get("ANTHROPIC_DEFAULT_HAIKU_MODEL")
                            .and_then(|value| value.as_str()),
                    )
                    .is_some_and(|(main, small)| !main.is_empty() && main == small);
                env_obj.insert(
                    "ANTHROPIC_BASE_URL".to_string(),
                    serde_json::Value::String(base_url),
                );
                env_obj.insert(
                    "ANTHROPIC_AUTH_TOKEN".to_string(),
                    serde_json::Value::String(api_key),
                );
                if !selected.is_empty() && selected != "(skip model)" {
                    env_obj.insert(
                        "ANTHROPIC_MODEL".to_string(),
                        serde_json::Value::String(selected.to_string()),
                    );
                    if was_mirroring {
                        env_obj.insert(
                            "ANTHROPIC_DEFAULT_HAIKU_MODEL".to_string(),
                            serde_json::Value::String(selected.to_string()),
                        );
                    }
                }
            }
            app.claude_detail_dirty = true;
            app.set_toast("Imported into editor — press s to save", false);
            Ok(())
        }
        app::SelectAction::CodexSetProfileModelProvider { id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut profile = droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            profile.model_provider = if selected == "openai" {
                "openai".to_string()
            } else if selected == "custom" {
                let mut provider_ids = profile.providers.keys().cloned().collect::<Vec<_>>();
                provider_ids.sort_by_key(|a| a.to_lowercase());
                provider_ids
                    .into_iter()
                    .next()
                    .unwrap_or_else(|| "custom".to_string())
            } else {
                selected
            };
            if profile.model_provider != "openai" {
                profile.auth_profile_name = None;
            }
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::CodexSetProfileAuthProfile { id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut profile = droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            if profile.model_provider != "openai" {
                return Err(anyhow::Error::msg(
                    "Auth profile is only used when model provider is openai",
                ));
            }
            profile.auth_profile_name = if selected == "(none)" {
                None
            } else {
                Some(selected)
            };
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::CodexSetProfileReasoningEffort { id } => {
            let mut profile = droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            profile.model_reasoning_effort = match selected.as_deref() {
                Some("(none)") | None => None,
                Some(v) => Some(v.to_string()),
            };
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::CodexSetProviderWireApi {
            profile_id,
            provider_id,
        } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut profile =
                droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            if let Some(provider) = profile.providers.get_mut(&provider_id) {
                provider.wire_api = Some(selected);
            } else {
                return Err(anyhow::Error::msg("Provider not found"));
            }
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::CodexSessionSetProvider { path } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            droidgear_core::codex_sessions::set_codex_session_provider_for_home(
                &app.home_dir,
                &path,
                &selected,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Session provider updated", false);
            Ok(())
        }
        app::SelectAction::CodexSetProviderReasoningEffort {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            if let Some(provider) = profile.providers.get_mut(&provider_id) {
                provider.model_reasoning_effort = match selected.as_deref() {
                    Some("(none)") | None => None,
                    Some(v) => Some(v.to_string()),
                };
            } else {
                return Err(anyhow::Error::msg("Provider not found"));
            }
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::OpenCodeImportProviders { id } => {
            let strategy = match selected.as_deref() {
                Some("replace") => "replace",
                _ => "skip",
            };
            let live =
                droidgear_core::opencode::read_opencode_current_config_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;

            if live.providers.is_empty() {
                return Err(anyhow::Error::msg("No providers found in live config"));
            }

            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;

            for (provider_id, cfg) in live.providers {
                let exists = profile.providers.contains_key(&provider_id);
                if exists && strategy == "skip" {
                    continue;
                }
                profile.providers.insert(provider_id, cfg);
            }
            for (provider_id, auth) in live.auth {
                let exists = profile.auth.contains_key(&provider_id);
                if exists && strategy == "skip" {
                    continue;
                }
                profile.auth.insert(provider_id, auth);
            }

            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Imported", false);
            Ok(())
        }
        app::SelectAction::OpenClawSetDefaultModel { id } => {
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            profile.default_model = match selected.as_deref() {
                Some("(none)") | None => None,
                Some(v) => Some(v.to_string()),
            };
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::OpenClawAddFailoverModel { id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let mut list = profile.failover_models.take().unwrap_or_default();
            if !list.iter().any(|r| r == &selected) {
                list.push(selected);
            }
            profile.failover_models = (!list.is_empty()).then_some(list);
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::OpenClawSetProviderApiType {
            profile_id,
            provider_id,
        } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.api = Some(selected);
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::OpenClawSetBlockStreamingDefault { id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let cfg = profile.block_streaming_config.get_or_insert({
                droidgear_core::openclaw::BlockStreamingConfig {
                    block_streaming_default: None,
                    block_streaming_break: None,
                    block_streaming_chunk: None,
                    block_streaming_coalesce: None,
                    telegram_channel: None,
                }
            });
            cfg.block_streaming_default = Some(selected);
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::OpenClawSetBlockStreamingBreak { id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let cfg = profile.block_streaming_config.get_or_insert({
                droidgear_core::openclaw::BlockStreamingConfig {
                    block_streaming_default: None,
                    block_streaming_break: None,
                    block_streaming_chunk: None,
                    block_streaming_coalesce: None,
                    telegram_channel: None,
                }
            });
            cfg.block_streaming_break = Some(selected);
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::OpenClawSetTelegramChunkMode { id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let cfg = profile.block_streaming_config.get_or_insert({
                droidgear_core::openclaw::BlockStreamingConfig {
                    block_streaming_default: None,
                    block_streaming_break: None,
                    block_streaming_chunk: None,
                    block_streaming_coalesce: None,
                    telegram_channel: None,
                }
            });
            let telegram = cfg.telegram_channel.get_or_insert({
                droidgear_core::openclaw::TelegramChannelConfig {
                    block_streaming: None,
                    chunk_mode: None,
                }
            });
            telegram.chunk_mode = Some(selected);
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::FactoryDraftSetProvider => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let Some(draft) = app.factory_draft.as_mut() else {
                return Ok(());
            };

            let (provider, default_base_url) = match selected.as_str() {
                "anthropic" => (
                    droidgear_core::factory_settings::Provider::Anthropic,
                    "https://api.anthropic.com",
                ),
                "generic-chat-completion-api" => (
                    droidgear_core::factory_settings::Provider::GenericChatCompletionApi,
                    "",
                ),
                _ => (
                    droidgear_core::factory_settings::Provider::Openai,
                    "https://api.openai.com",
                ),
            };

            draft.provider = provider;
            if draft.base_url.trim().is_empty() {
                draft.base_url = default_base_url.to_string();
            }
            Ok(())
        }
        app::SelectAction::FactorySaveFavorites => {
            let selected = app.pending_multi_selected.take().unwrap_or_default();
            let next_favorites = app
                .model_favorites
                .iter()
                .enumerate()
                .filter(|(index, _)| selected.get(*index).copied().unwrap_or(false))
                .map(|(_, favorite)| favorite.clone())
                .collect::<Vec<_>>();
            droidgear_core::factory_settings::save_model_favorites_for_home(
                &app.home_dir,
                next_favorites,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Favorites saved", false);
            Ok(())
        }
        app::SelectAction::FactoryDraftSetReasoningEffort => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let Some(draft) = app.factory_draft.as_mut() else {
                return Ok(());
            };

            let thinking_format = factory_reasoning_format(draft.extra_args.as_ref());
            apply_factory_reasoning(&mut draft.extra_args, &selected, thinking_format);
            Ok(())
        }
        app::SelectAction::FactoryDraftSetReasoningFormat => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let Some(draft) = app.factory_draft.as_mut() else {
                return Ok(());
            };

            let effort = factory_reasoning_effort(draft.extra_args.as_ref());
            let thinking_format = selected == "thinking";
            apply_factory_reasoning(&mut draft.extra_args, &effort, thinking_format);
            Ok(())
        }
        app::SelectAction::McpDraftSetType => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let Some(server) = app.mcp_edit_draft.as_mut() else {
                return Ok(());
            };

            let server_type = match selected.as_str() {
                "http" => droidgear_core::mcp::McpServerType::Http,
                _ => droidgear_core::mcp::McpServerType::Stdio,
            };
            server.config.server_type = server_type.clone();

            match server_type {
                droidgear_core::mcp::McpServerType::Stdio => {
                    server.config.url = None;
                    server.config.headers = None;
                }
                droidgear_core::mcp::McpServerType::Http => {
                    server.config.command = None;
                    server.config.args = None;
                    server.config.env = None;
                }
            }

            Ok(())
        }
        app::SelectAction::ChannelsDraftSetType => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let Some(channel) = app.channels_edit_draft.as_mut() else {
                return Ok(());
            };

            let default_base_url = |t: &droidgear_core::channel::ChannelType| match t {
                droidgear_core::channel::ChannelType::NewApi => "https://api.newapi.ai",
                droidgear_core::channel::ChannelType::Sub2Api => "",
                droidgear_core::channel::ChannelType::CliProxyApi => "",
                droidgear_core::channel::ChannelType::Ollama => "http://localhost:11434",
                droidgear_core::channel::ChannelType::LmStudio => "http://localhost:1234",
                droidgear_core::channel::ChannelType::General => "",
                droidgear_core::channel::ChannelType::DeepSeek => "https://api.deepseek.com",
            };

            let old_default = default_base_url(&channel.channel_type);
            let is_existing = app.channels.iter().any(|c| c.id == channel.id);
            let should_set_default = !is_existing
                && (channel.base_url.trim().is_empty() || channel.base_url.trim() == old_default);

            let new_type = match selected.as_str() {
                "new-api" => droidgear_core::channel::ChannelType::NewApi,
                "sub-2-api" => droidgear_core::channel::ChannelType::Sub2Api,
                "cli-proxy-api" => droidgear_core::channel::ChannelType::CliProxyApi,
                "ollama" => droidgear_core::channel::ChannelType::Ollama,
                "lm-studio" => droidgear_core::channel::ChannelType::LmStudio,
                "deep-seek" => droidgear_core::channel::ChannelType::DeepSeek,
                _ => droidgear_core::channel::ChannelType::General,
            };

            channel.channel_type = new_type.clone();
            if should_set_default {
                channel.base_url = default_base_url(&new_type).to_string();
            }

            Ok(())
        }
        app::SelectAction::OpenClawSubagentSetToolsProfile { id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut subagents =
                droidgear_core::openclaw::read_openclaw_subagents_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;
            if let Some(agent) = subagents.iter_mut().find(|a| a.id == id) {
                let profile = if selected.is_empty() || selected == "(none)" {
                    None
                } else {
                    Some(selected)
                };
                agent.tools = Some(droidgear_core::openclaw::OpenClawSubAgentTools { profile });
            }
            droidgear_core::openclaw::save_openclaw_subagents_for_home(&app.home_dir, subagents)
                .map_err(anyhow::Error::msg)?;
            refresh_openclaw_subagents(app);
            // Update detail if viewing
            if let Some(detail) = app.openclaw_subagent_detail.as_ref() {
                if detail.id == id {
                    app.openclaw_subagent_detail =
                        app.openclaw_subagents.iter().find(|a| a.id == id).cloned();
                }
            }
            Ok(())
        }
        app::SelectAction::MissionsSetWorkerModel => {
            let Some(selected) = selected else {
                return Ok(());
            };
            app.mission_settings.worker_model = if selected == "(not set)" {
                None
            } else {
                Some(selected)
            };
            droidgear_core::factory_settings::save_mission_model_settings_for_home(
                &app.home_dir,
                app.mission_settings.clone(),
            )
            .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::SelectAction::MissionsSetWorkerReasoningEffort => {
            let Some(selected) = selected else {
                return Ok(());
            };
            app.mission_settings.worker_reasoning_effort = if selected == "(not set)" {
                None
            } else {
                Some(selected)
            };
            droidgear_core::factory_settings::save_mission_model_settings_for_home(
                &app.home_dir,
                app.mission_settings.clone(),
            )
            .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::SelectAction::MissionsSetValidationWorkerModel => {
            let Some(selected) = selected else {
                return Ok(());
            };
            app.mission_settings.validation_worker_model = if selected == "(not set)" {
                None
            } else {
                Some(selected)
            };
            droidgear_core::factory_settings::save_mission_model_settings_for_home(
                &app.home_dir,
                app.mission_settings.clone(),
            )
            .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::SelectAction::MissionsSetValidationWorkerReasoningEffort => {
            let Some(selected) = selected else {
                return Ok(());
            };
            app.mission_settings.validation_worker_reasoning_effort = if selected == "(not set)" {
                None
            } else {
                Some(selected)
            };
            droidgear_core::factory_settings::save_mission_model_settings_for_home(
                &app.home_dir,
                app.mission_settings.clone(),
            )
            .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::SelectAction::PiSetProviderApi {
            profile_id,
            provider_id,
        } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.api = Some(selected);
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::PiPickSubscriptionModelDefault { provider_id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut settings = pi_settings_draft(app)?;
            settings.default_provider = Some(provider_id.clone());
            settings.default_model = Some(selected.clone());
            if provider_id == droidgear_core::pi_subscriptions::GOOGLE_AI_ULTRA_PROVIDER_ID {
                let valid = settings
                    .default_thinking_level
                    .as_deref()
                    .is_some_and(|lvl| {
                        matches!(
                            (selected.as_str(), lvl),
                            (
                                "gemini-3.5-flash-lite",
                                "minimal" | "low" | "medium" | "high"
                            ) | ("gemini-4-carbon", "low" | "medium" | "high")
                                | (
                                    "gemini-4-hydrogen" | "gemini-4-neon",
                                    "low" | "medium" | "high" | "xhigh"
                                )
                        )
                    });
                if !valid {
                    settings.default_thinking_level = None;
                }
            }
            droidgear_core::pi::save_pi_settings_for_home(&app.home_dir, &settings)
                .map_err(anyhow::Error::msg)?;
            refresh_pi_subscriptions(app);
            app.set_toast(
                format!("Default model set to {provider_id} / {selected}"),
                false,
            );
            Ok(())
        }
        app::SelectAction::DshSetProviderApi { provider_id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.api = Some(selected);
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::SelectAction::DshImportFromChannel { provider_id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let channel = app
                .channels
                .iter()
                .find(|c| c.enabled && format!("{} ({})", c.name, c.base_url) == selected);
            let Some(channel) = channel else {
                return Err(anyhow::anyhow!("Channel not found"));
            };

            app.dsh_import_pending_base_url = Some(channel.base_url.clone());

            let api_key =
                resolve_channel_api_key(app, &channel.id, &channel.channel_type, &channel.base_url);

            let Some(api_key) = api_key else {
                app.modal = Some(app::Modal::Input {
                    title: "API key for import".to_string(),
                    value: String::new(),
                    cursor: usize::MAX,
                    is_secret: true,
                    action: app::InputAction::DshImportSetApiKey { provider_id },
                });
                return Ok(());
            };

            app.dsh_import_pending_api_key = Some(api_key.clone());
            let models = droidgear_core::channel::fetch_models_by_api_key_blocking(
                &channel.base_url,
                &api_key,
                None,
            )
            .map_err(|e| anyhow::anyhow!("{e}"))?;
            app.dsh_import_pending_models = Some(models.clone());
            let selected_bools: Vec<bool> = vec![true; models.len()];
            app.pending_multi_selected = Some(selected_bools.clone());
            let options: Vec<String> = models.iter().map(|m| m.id.clone()).collect();
            app.modal = Some(app::Modal::MultiSelect {
                title: "Select models to import (Tab/c: confirm)".to_string(),
                options,
                selected: selected_bools,
                index: 0,
                action: app::SelectAction::DshImportToggleModel { provider_id },
            });
            Ok(())
        }
        app::SelectAction::DshImportToggleModel { provider_id } => {
            let models = app.dsh_import_pending_models.take().unwrap_or_default();
            let selected = app.pending_multi_selected.take().unwrap_or_default();
            let api_key = app.dsh_import_pending_api_key.take().unwrap_or_default();
            let base_url = app.dsh_import_pending_base_url.take().unwrap_or_default();

            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };

            let dsh_models: Vec<droidgear_core::dsh::DshModel> = models
                .into_iter()
                .enumerate()
                .filter(|(i, _)| selected.get(*i).copied().unwrap_or(false))
                .map(|(_, m)| droidgear_core::dsh::DshModel {
                    id: m.id,
                    name: m.name,
                    ..Default::default()
                })
                .collect();

            provider.base_url = Some(base_url);
            provider.api_key_env = Some(super::keys_dsh::dsh_default_api_key_env(&provider_id));
            provider.api = app.dsh_import_pending_api_type.take();
            provider.models = dsh_models;
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;

            // Store the API key in the credentials refs under the env name.
            let env_name = super::keys_dsh::dsh_default_api_key_env(&provider_id);
            droidgear_core::dsh::save_dsh_credential_ref_for_home(
                &app.home_dir,
                &env_name,
                &api_key,
            )
            .map_err(anyhow::Error::msg)?;

            app.dsh_import_pending_provider_id = None;
            app.set_toast("Imported from channel", false);
            Ok(())
        }
        app::SelectAction::DshAddFetchedModels { provider_id } => {
            let models = app.dsh_fetch_pending_models.take().unwrap_or_default();
            let selected = app.pending_multi_selected.take().unwrap_or_default();

            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };

            let mut added = 0usize;
            for (i, model) in models.into_iter().enumerate() {
                if !selected.get(i).copied().unwrap_or(false) {
                    continue;
                }
                if provider.models.iter().any(|m| m.id == model.id) {
                    continue;
                }
                provider.models.push(model);
                added += 1;
            }
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            if added > 0 {
                app.set_toast(format!("Fetched models: {added} added"), false);
            } else {
                app.set_toast("No new models from provider", false);
            }
            Ok(())
        }
        app::SelectAction::DshSetModelInput {
            provider_id,
            model_index,
        } => {
            let Some(label) = selected else {
                return Ok(());
            };
            let input = super::keys_dsh::dsh_model_input_from_label(&label);
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.input = input;
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            app.set_toast("Saved", false);
            refresh_dsh(app);
            Ok(())
        }
        app::SelectAction::PiImportFromChannel {
            profile_id,
            provider_id,
        } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            // Find the matching channel by reconstructing the display string
            let channel = app
                .channels
                .iter()
                .find(|c| c.enabled && format!("{} ({})", c.name, c.base_url) == selected);
            let Some(channel) = channel else {
                return Err(anyhow::anyhow!("Channel not found"));
            };

            app.pi_import_pending_channel_id = Some(channel.id.clone());
            app.pi_import_pending_base_url = Some(channel.base_url.clone());

            // Check if this is a token-based channel (NewApi/Sub2Api)
            let is_token_based = matches!(
                channel.channel_type,
                droidgear_core::channel::ChannelType::NewApi
                    | droidgear_core::channel::ChannelType::Sub2Api
            );

            if is_token_based {
                // Token-based channel: fetch tokens for user to select
                if let Ok(Some((username, password))) =
                    droidgear_core::channel::get_channel_credentials_for_home(
                        &app.home_dir,
                        &channel.id,
                    )
                {
                    if !password.is_empty() {
                        match droidgear_core::channel::fetch_channel_tokens_blocking(
                            channel.channel_type.clone(),
                            &channel.base_url,
                            &username,
                            &password,
                        ) {
                            Ok(tokens) => {
                                let options: Vec<String> = tokens
                                    .iter()
                                    .map(|t| format!("{} ({})", t.name, t.key))
                                    .collect();
                                if options.is_empty() {
                                    return Err(anyhow::anyhow!(
                                        "No tokens available for this channel"
                                    ));
                                }
                                // Store tokens for platform lookup
                                app.pi_import_pending_tokens = Some(tokens);
                                app.modal = Some(app::Modal::Select {
                                    title: "Select token".to_string(),
                                    options,
                                    index: 0,
                                    action: app::SelectAction::PiImportSetToken {
                                        profile_id,
                                        provider_id,
                                    },
                                });
                            }
                            Err(e) => {
                                return Err(anyhow::anyhow!("Failed to fetch tokens: {}", e));
                            }
                        }
                    } else {
                        // No password stored, fall through to API key prompt
                        app.modal = Some(app::Modal::Input {
                            title: "API key for import".to_string(),
                            value: String::new(),
                            cursor: usize::MAX,
                            is_secret: true,
                            action: app::InputAction::PiImportSetApiKey {
                                profile_id,
                                provider_id,
                            },
                        });
                    }
                } else {
                    // No credentials found, prompt for API key
                    app.modal = Some(app::Modal::Input {
                        title: "API key for token-based channel".to_string(),
                        value: String::new(),
                        cursor: usize::MAX,
                        is_secret: true,
                        action: app::InputAction::PiImportSetApiKey {
                            profile_id,
                            provider_id,
                        },
                    });
                }
            } else {
                // API-key channel (General/Ollama/CliProxyApi): try to resolve key
                let api_key = resolve_channel_api_key(
                    app,
                    &channel.id,
                    &channel.channel_type,
                    &channel.base_url,
                );

                if let Some(api_key) = api_key {
                    // Auto-resolve succeeded: fetch models
                    match droidgear_core::channel::fetch_models_by_api_key_blocking(
                        &channel.base_url,
                        &api_key,
                        None,
                    ) {
                        Ok(models) => {
                            // Store models and show MultiSelect
                            app.pi_import_pending_models = Some(models.clone());
                            let selected_bools: Vec<bool> = vec![true; models.len()];
                            app.pending_multi_selected = Some(selected_bools.clone());
                            app.pi_import_pending_api_key = Some(api_key);

                            let options: Vec<String> =
                                models.iter().map(|m| m.id.clone()).collect();
                            app.modal = Some(app::Modal::MultiSelect {
                                title: "Select models to import (Tab/c: confirm)".to_string(),
                                options,
                                selected: selected_bools,
                                index: 0,
                                action: app::SelectAction::PiImportToggleModel {
                                    profile_id,
                                    provider_id,
                                },
                            });
                        }
                        Err(e) => {
                            // Models fetch failed - prompt for a different API key
                            app.modal = Some(app::Modal::Input {
                                title: format!("API key for import (error: {e})"),
                                value: api_key,
                                cursor: usize::MAX,
                                is_secret: true,
                                action: app::InputAction::PiImportSetApiKey {
                                    profile_id,
                                    provider_id,
                                },
                            });
                        }
                    }
                } else {
                    // No API key found in channel: prompt for it
                    app.modal = Some(app::Modal::Input {
                        title: "API key for import".to_string(),
                        value: String::new(),
                        cursor: usize::MAX,
                        is_secret: true,
                        action: app::InputAction::PiImportSetApiKey {
                            profile_id,
                            provider_id,
                        },
                    });
                }
            }
            Ok(())
        }
        app::SelectAction::PiImportSetToken {
            profile_id,
            provider_id,
        } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            // Parse token key from the selected option (format: "name (key)")
            let api_key = if let Some(idx) = selected.rfind(" (") {
                selected[idx + 2..selected.len() - 1].to_string()
            } else {
                selected.to_string()
            };
            let base_url = app.pi_import_pending_base_url.clone().unwrap_or_default();

            // Look up the selected token to get its platform
            let platform = app.pi_import_pending_tokens.as_ref().and_then(|tokens| {
                tokens.iter().find_map(|t| {
                    let display = format!("{} ({})", t.name, t.key);
                    if display == selected {
                        t.platform.clone()
                    } else {
                        None
                    }
                })
            });

            // Infer API type from platform (matching GUI's inferPiApiType)
            let api_type = match platform.as_deref() {
                Some("anthropic") | Some("claude") => "anthropic-messages",
                Some("gemini") => "google-generative-ai",
                _ => "openai-completions",
            }
            .to_string();
            app.pi_import_pending_api_type = Some(api_type);

            // Fetch models using the selected token
            let models = droidgear_core::channel::fetch_models_by_api_key_blocking(
                &base_url,
                &api_key,
                platform.as_deref(),
            )
            .map_err(|e| anyhow::anyhow!("{}", e))?;

            // Store models and show MultiSelect
            app.pi_import_pending_models = Some(models.clone());
            let selected_bools: Vec<bool> = vec![true; models.len()];
            app.pending_multi_selected = Some(selected_bools.clone());
            app.pi_import_pending_api_key = Some(api_key);

            let options: Vec<String> = models.iter().map(|m| m.id.clone()).collect();
            app.modal = Some(app::Modal::MultiSelect {
                title: "Select models to import (Tab/c: confirm)".to_string(),
                options,
                selected: selected_bools,
                index: 0,
                action: app::SelectAction::PiImportToggleModel {
                    profile_id,
                    provider_id,
                },
            });
            Ok(())
        }
        app::SelectAction::PiImportToggleModel {
            profile_id,
            provider_id,
        } => {
            // User confirmed the model selection - import selected models
            let models = app.pi_import_pending_models.take().unwrap_or_default();
            let selected = app.pending_multi_selected.take().unwrap_or_default();
            let api_key = app.pi_import_pending_api_key.take().unwrap_or_default();
            let base_url = app.pi_import_pending_base_url.take().unwrap_or_default();

            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;

            let pi_models: Vec<droidgear_core::pi::PiModel> = models
                .into_iter()
                .enumerate()
                .filter(|(i, _)| i < &selected.len() && selected[*i])
                .map(|(_, m)| {
                    let mut model = droidgear_core::pi::PiModel {
                        id: m.id,
                        name: m.name,
                        ..Default::default()
                    };
                    droidgear_core::pi::enrich_pi_model_from_registry(&mut model);
                    model
                })
                .collect();

            if let Some(provider) = profile.providers.get_mut(&provider_id) {
                provider.base_url = Some(base_url);
                provider.api_key = Some(api_key);
                provider.api = app
                    .pi_import_pending_api_type
                    .take()
                    .or_else(|| Some("openai-completions".to_string()));
                provider.models = pi_models;
            }

            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile.clone())
                .map_err(anyhow::Error::msg)?;
            app.pi_detail = Some(profile);
            app.pi_import_pending_provider_id = None;
            app.set_toast("Imported from channel", false);
            Ok(())
        }
        app::SelectAction::PiAddProviderFromChannel {
            profile_id,
            provider_id,
        } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            // Find the matching channel by reconstructing the display string
            let channel = app
                .channels
                .iter()
                .find(|c| c.enabled && format!("{} ({})", c.name, c.base_url) == selected);
            let Some(channel) = channel else {
                return Err(anyhow::anyhow!("Channel not found"));
            };

            app.pi_import_pending_channel_id = Some(channel.id.clone());
            app.pi_import_pending_base_url = Some(channel.base_url.clone());

            // Check if this is a token-based channel (NewApi/Sub2Api)
            let is_token_based = matches!(
                channel.channel_type,
                droidgear_core::channel::ChannelType::NewApi
                    | droidgear_core::channel::ChannelType::Sub2Api
            );

            if is_token_based {
                // Token-based channel: fetch tokens for user to select
                if let Ok(Some((username, password))) =
                    droidgear_core::channel::get_channel_credentials_for_home(
                        &app.home_dir,
                        &channel.id,
                    )
                {
                    if !password.is_empty() {
                        match droidgear_core::channel::fetch_channel_tokens_blocking(
                            channel.channel_type.clone(),
                            &channel.base_url,
                            &username,
                            &password,
                        ) {
                            Ok(tokens) => {
                                let options: Vec<String> = tokens
                                    .iter()
                                    .map(|t| format!("{} ({})", t.name, t.key))
                                    .collect();
                                if options.is_empty() {
                                    return Err(anyhow::anyhow!(
                                        "No tokens available for this channel"
                                    ));
                                }
                                // Store tokens for platform lookup
                                app.pi_import_pending_tokens = Some(tokens);
                                app.modal = Some(app::Modal::Select {
                                    title: "Select token".to_string(),
                                    options,
                                    index: 0,
                                    action: app::SelectAction::PiImportSetToken {
                                        profile_id,
                                        provider_id,
                                    },
                                });
                            }
                            Err(e) => {
                                return Err(anyhow::anyhow!("Failed to fetch tokens: {}", e));
                            }
                        }
                    } else {
                        // No password stored, fall through to API key prompt
                        app.modal = Some(app::Modal::Input {
                            title: "API key for import".to_string(),
                            value: String::new(),
                            cursor: usize::MAX,
                            is_secret: true,
                            action: app::InputAction::PiImportSetApiKey {
                                profile_id,
                                provider_id,
                            },
                        });
                    }
                } else {
                    // No credentials found, prompt for API key
                    app.modal = Some(app::Modal::Input {
                        title: "API key for token-based channel".to_string(),
                        value: String::new(),
                        cursor: usize::MAX,
                        is_secret: true,
                        action: app::InputAction::PiImportSetApiKey {
                            profile_id,
                            provider_id,
                        },
                    });
                }
            } else {
                // API-key channel (General/Ollama/CliProxyApi): try to resolve key
                let api_key = resolve_channel_api_key(
                    app,
                    &channel.id,
                    &channel.channel_type,
                    &channel.base_url,
                );

                if let Some(api_key) = api_key {
                    // Auto-resolve succeeded: fetch models and show MultiSelect
                    match droidgear_core::channel::fetch_models_by_api_key_blocking(
                        &channel.base_url,
                        &api_key,
                        None,
                    ) {
                        Ok(models) => {
                            // Store models and show MultiSelect
                            app.pi_import_pending_models = Some(models.clone());
                            let selected_bools: Vec<bool> = vec![true; models.len()];
                            app.pending_multi_selected = Some(selected_bools.clone());
                            app.pi_import_pending_api_key = Some(api_key);

                            let options: Vec<String> =
                                models.iter().map(|m| m.id.clone()).collect();
                            app.modal = Some(app::Modal::MultiSelect {
                                title: "Select models to import (Tab/c: confirm)".to_string(),
                                options,
                                selected: selected_bools,
                                index: 0,
                                action: app::SelectAction::PiImportToggleModel {
                                    profile_id,
                                    provider_id,
                                },
                            });
                        }
                        Err(e) => {
                            // Models fetch failed - prompt for a different API key
                            app.modal = Some(app::Modal::Input {
                                title: format!("API key for import (error: {e})"),
                                value: api_key,
                                cursor: usize::MAX,
                                is_secret: true,
                                action: app::InputAction::PiImportSetApiKey {
                                    profile_id,
                                    provider_id,
                                },
                            });
                        }
                    }
                } else {
                    // No API key found in channel: prompt for it
                    app.modal = Some(app::Modal::Input {
                        title: "API key for import".to_string(),
                        value: String::new(),
                        cursor: usize::MAX,
                        is_secret: true,
                        action: app::InputAction::PiImportSetApiKey {
                            profile_id,
                            provider_id,
                        },
                    });
                }
            }
            Ok(())
        }
        app::SelectAction::HermesImportFromChannel {
            profile_id,
            model_index,
        } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            // Find the matching channel by reconstructing the display string
            let channel = app
                .channels
                .iter()
                .find(|c| c.enabled && format!("{} ({})", c.name, c.base_url) == selected);
            let Some(channel) = channel else {
                return Err(anyhow::anyhow!("Channel not found"));
            };
            // Store channel info as pending import state; prompt for API key next
            app.hermes_import_pending_base_url = Some(channel.base_url.clone());
            app.hermes_import_pending_provider = Some("custom".to_string());
            app.hermes_import_pending_name = Some(channel.name.clone());
            app.modal = Some(app::Modal::Input {
                title: "API key for import".to_string(),
                value: String::new(),
                cursor: usize::MAX,
                is_secret: true,
                action: app::InputAction::HermesImportSetApiKey {
                    id: profile_id,
                    model_index,
                },
            });
            Ok(())
        }
        app::SelectAction::HermesSetProfileReasoningEffort { id } => {
            let mut profile =
                droidgear_core::hermes::get_hermes_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            profile.reasoning_effort = selected.and_then(|s| {
                if s == "(none)" {
                    None
                } else {
                    Some(s.to_string())
                }
            });
            droidgear_core::hermes::save_hermes_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::SelectAction::DshConfigSetField {
            entry_id,
            field_name,
            kind,
        } => {
            if let Some(value) = selected {
                super::keys_dsh_config::dsh_config_save_field_value(
                    app,
                    &entry_id,
                    &field_name,
                    &kind,
                    &value,
                )?;
            }
            Ok(())
        }
        app::SelectAction::OmpImportCustomProviderFromChannel { provider_id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let channel = app
                .channels
                .iter()
                .find(|c| c.enabled && format!("{} ({})", c.name, c.base_url) == selected)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("Channel not found"))?;
            app.pi_import_pending_channel_id = Some(channel.id.clone());
            app.pi_import_pending_base_url = Some(channel.base_url.clone());
            let key =
                resolve_channel_api_key(app, &channel.id, &channel.channel_type, &channel.base_url);
            if let Some(key) = key {
                let models = droidgear_core::channel::fetch_models_by_api_key_blocking(
                    &channel.base_url,
                    &key,
                    None,
                )
                .map_err(anyhow::Error::msg)?;
                app.pi_import_pending_models = Some(models.clone());
                app.pi_import_pending_api_key = Some(key);
                let selected_bools = vec![true; models.len()];
                app.pending_multi_selected = Some(selected_bools.clone());
                app.modal = Some(app::Modal::MultiSelect {
                    title: "Select models to import (Tab/c: confirm)".to_string(),
                    options: models.iter().map(|m| m.id.clone()).collect(),
                    selected: selected_bools,
                    index: 0,
                    action: app::SelectAction::OmpImportCustomProviderModels { provider_id },
                });
            } else {
                app.modal = Some(app::Modal::Input {
                    title: "API key for import".to_string(),
                    value: String::new(),
                    cursor: usize::MAX,
                    is_secret: true,
                    action: app::InputAction::OmpImportCustomProviderApiKey { provider_id },
                });
            }
            Ok(())
        }
        app::SelectAction::OmpImportCustomProviderModels { provider_id } => {
            let models = app.pi_import_pending_models.take().unwrap_or_default();
            let selected = app.pending_multi_selected.take().unwrap_or_default();
            let base_url = app.pi_import_pending_base_url.take().unwrap_or_default();
            let api_key = app.pi_import_pending_api_key.take().unwrap_or_default();
            let channel_id = app.pi_import_pending_channel_id.take().unwrap_or_default();
            let channel = app
                .channels
                .iter()
                .find(|channel| channel.id == channel_id)
                .cloned();
            let current = droidgear_core::omp::read_omp_custom_providers_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let existing = current
                .providers
                .into_iter()
                .find(|p| p.provider_id == provider_id)
                .map(|p| p.config);
            let model_ids: Vec<String> = models
                .iter()
                .enumerate()
                .filter(|(i, _)| *i < selected.len() && selected[*i])
                .map(|(_, m)| m.id.clone())
                .collect();
            // One shared inference for the GUI dialog and this screen: base URL,
            // protocol and the registry-enriched model specs come from core.
            let input = droidgear_core::omp_import::OmpChannelImportInput {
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
                provider_id: provider_id.clone(),
                model_ids,
                channel_models: models
                    .iter()
                    .map(|model| droidgear_core::omp_import::OmpChannelModel {
                        id: model.id.clone(),
                        name: model.name.clone(),
                    })
                    .collect(),
                existing_provider_ids: Vec::new(),
                existing,
            };
            let prepared = droidgear_core::omp_import::prepare_omp_channel_import(&input)
                .map_err(anyhow::Error::msg)?;
            let reconcile = droidgear_core::omp::save_omp_custom_provider_for_home(
                &app.home_dir,
                &prepared.provider_id,
                prepared.provider,
            )
            .map_err(anyhow::Error::msg)?;
            report_omp_reconcile(app, &reconcile);
            refresh_omp_custom_providers(app);
            app.set_toast("Imported from channel", false);
            Ok(())
        }
        app::SelectAction::MinimaxSetProviderEnabled { provider_id } => {
            let Some(value) = selected.as_deref() else {
                return Ok(());
            };
            let enabled = value == "true";
            update_minimax_draft(app, &provider_id, |provider| {
                provider.enabled = Some(enabled);
            })?;
            Ok(())
        }
        app::SelectAction::MinimaxSetProviderApi { provider_id } => {
            let Some(value) = selected.as_deref() else {
                return Ok(());
            };
            let api = value.to_string();
            update_minimax_draft(app, &provider_id, |provider| {
                provider.api = Some(api);
            })?;
            Ok(())
        }
        app::SelectAction::MinimaxSetModelEnabled {
            provider_id,
            model_id,
        } => {
            let Some(value) = selected.as_deref() else {
                return Ok(());
            };
            let enabled = value == "true";
            update_minimax_model(app, &provider_id, &model_id, |model| {
                model.enabled = Some(enabled);
            })?;
            Ok(())
        }
        app::SelectAction::MinimaxSetModelReasoning {
            provider_id,
            model_id,
        } => {
            let Some(value) = selected.as_deref() else {
                return Ok(());
            };
            let reasoning = value == "true";
            update_minimax_model(app, &provider_id, &model_id, |model| {
                model.reasoning = Some(reasoning);
            })?;
            Ok(())
        }
        app::SelectAction::MinimaxSetModelToolCall {
            provider_id,
            model_id,
        } => {
            let Some(value) = selected.as_deref() else {
                return Ok(());
            };
            let tool_call = value == "true";
            update_minimax_model(app, &provider_id, &model_id, |model| {
                model.tool_call = Some(tool_call);
            })?;
            Ok(())
        }
        app::SelectAction::MinimaxSetRuntimeDefaultModel => {
            let Some(value) = selected.as_deref() else {
                return Ok(());
            };
            droidgear_core::minimax::set_minimax_runtime_value_for_home(
                &app.home_dir,
                "defaultModel",
                Some(value),
            )
            .map_err(anyhow::Error::msg)?;
            refresh_minimax(app);
            app.set_toast(format!("defaultModel = {value}"), false);
            Ok(())
        }
        app::SelectAction::MinimaxSetRuntimePermissionMode => {
            let Some(value) = selected.as_deref() else {
                return Ok(());
            };
            droidgear_core::minimax::set_minimax_runtime_value_for_home(
                &app.home_dir,
                "permissionMode",
                Some(value),
            )
            .map_err(anyhow::Error::msg)?;
            refresh_minimax(app);
            app.set_toast(format!("permissionMode = {value}"), false);
            Ok(())
        }
        app::SelectAction::MinimaxSetRuntimeModelSource => {
            let Some(value) = selected.as_deref() else {
                return Ok(());
            };
            droidgear_core::minimax::set_minimax_runtime_value_for_home(
                &app.home_dir,
                "minimaxModelSource",
                Some(value),
            )
            .map_err(anyhow::Error::msg)?;
            refresh_minimax(app);
            app.set_toast(format!("minimaxModelSource = {value}"), false);
            Ok(())
        }
        app::SelectAction::MinimaxImportProviderFromChannel { provider_id } => {
            let Some(selected) = selected else {
                return Ok(());
            };
            let channel = app
                .channels
                .iter()
                .find(|c| c.enabled && format!("{} ({})", c.name, c.base_url) == selected)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("Channel not found"))?;
            app.minimax_import_pending_channel_id = Some(channel.id.clone());
            app.minimax_import_pending_base_url = Some(channel.base_url.clone());
            let key =
                resolve_channel_api_key(app, &channel.id, &channel.channel_type, &channel.base_url);
            if let Some(key) = key {
                super::minimax_import::open_minimax_model_selection(app, provider_id, key)?;
            } else {
                app.modal = Some(app::Modal::Input {
                    title: "API key for import".to_string(),
                    value: String::new(),
                    cursor: usize::MAX,
                    is_secret: true,
                    action: app::InputAction::MinimaxImportProviderApiKey { provider_id },
                });
            }
            Ok(())
        }
        app::SelectAction::MinimaxImportProviderModels { provider_id } => {
            super::minimax_import::apply_minimax_channel_import(app, provider_id.as_deref())?;
            Ok(())
        }
        app::SelectAction::AntigravitySelectCliField { field } => {
            let Some(value) = selected.as_deref() else {
                return Ok(());
            };
            let mut cfg =
                droidgear_core::antigravity::read_antigravity_config_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;
            match field.as_str() {
                "model" => {
                    cfg.cli.model = if value == "(unset)" {
                        None
                    } else {
                        Some(value.to_string())
                    };
                }
                "orchestratorPlanner" => {
                    cfg.cli.orchestrator_planner = if value == "(unset)" {
                        None
                    } else {
                        Some(value.to_string())
                    };
                }
                "orchestratorExecutor" => {
                    cfg.cli.orchestrator_executor = if value == "(unset)" {
                        None
                    } else {
                        Some(value.to_string())
                    };
                }
                "agentMode" => {
                    cfg.cli.agent_mode = match value {
                        "(unset)" => None,
                        "default" => Some(String::new()),
                        other => Some(other.to_string()),
                    };
                }
                "toolPermission" => cfg.cli.tool_permission = Some(value.to_string()),
                "artifactReviewPolicy" => {
                    cfg.cli.artifact_review_policy = Some(value.to_string());
                }
                "colorScheme" => cfg.cli.color_scheme = Some(value.to_string()),
                "altScreenMode" => cfg.cli.alt_screen_mode = Some(value.to_string()),
                "verbosity" => cfg.cli.verbosity = Some(value.to_string()),
                "runningLightSpeed" => cfg.cli.running_light_speed = Some(value.to_string()),
                "queuedMessages" => cfg.cli.queued_messages = Some(value.to_string()),
                "pickerGrouping" => cfg.cli.picker_grouping = Some(value.to_string()),
                "editorMode" => cfg.cli.editor_mode = Some(value.to_string()),
                _ => {}
            }
            droidgear_core::antigravity::save_antigravity_cli_settings_for_home(
                &app.home_dir,
                &cfg.cli,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_antigravity_config(app);
            app.set_toast(format!("{field} = {value}"), false);
            Ok(())
        }
        app::SelectAction::AntigravitySelectDesktopField { field } => {
            let Some(value) = selected.as_deref() else {
                return Ok(());
            };
            let mut cfg =
                droidgear_core::antigravity::read_antigravity_config_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;
            let next = (value != "(unset)").then(|| value.to_string());
            match field.as_str() {
                "permissionPreset" => cfg.desktop.permission_preset = next,
                "autoExecutionPolicy" => cfg.desktop.auto_execution_policy = next,
                "nonWorkspaceFileAccessPolicy" => {
                    cfg.desktop.non_workspace_file_access_policy = next;
                }
                _ => {}
            }
            droidgear_core::antigravity::save_antigravity_desktop_settings_for_home(
                &app.home_dir,
                &cfg.desktop,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_antigravity_config(app);
            app.set_toast(format!("{field} = {value}"), false);
            Ok(())
        }
    }
}

fn omp_open_model_selection(
    app: &mut app::App,
    provider_id: String,
    api_key: String,
) -> anyhow::Result<()> {
    let base_url = app
        .pi_import_pending_base_url
        .clone()
        .ok_or_else(|| anyhow::anyhow!("No pending channel import"))?;
    let models =
        droidgear_core::channel::fetch_models_by_api_key_blocking(&base_url, &api_key, None)
            .map_err(anyhow::Error::msg)?;
    app.pi_import_pending_models = Some(models.clone());
    app.pi_import_pending_api_key = Some(api_key);
    let selected = vec![true; models.len()];
    app.pending_multi_selected = Some(selected.clone());
    app.modal = Some(app::Modal::MultiSelect {
        title: "Select models to import (Tab/c: confirm)".to_string(),
        options: models.iter().map(|m| m.id.clone()).collect(),
        selected,
        index: 0,
        action: app::SelectAction::OmpImportCustomProviderModels { provider_id },
    });
    Ok(())
}

/// Fetches the model list for a channel and opens the model Select for a
/// Claude settings import. Mirrors the GUI ImportFromChannelDialog flow
/// (channel → key/token → model → write into the editor).
fn claude_import_fetch_models(
    app: &mut app::App,
    channel: &droidgear_core::channel::ApiChannel,
    api_key: &str,
) {
    match droidgear_core::channel::fetch_models_by_api_key_blocking(
        &channel.base_url,
        api_key,
        None,
    ) {
        Ok(models) => {
            app.claude_import_pending_base_url = Some(channel.base_url.clone());
            app.claude_import_pending_api_key = Some(api_key.to_string());
            let mut options = vec!["(skip model)".to_string()];
            options.extend(models.iter().map(|m| m.id.clone()));
            app.modal = Some(app::Modal::Select {
                title: format!("Select Model ({})", channel.name),
                options,
                index: 0,
                action: app::SelectAction::ClaudeSettingsImportModel,
            });
        }
        Err(e) => {
            app.set_toast(format!("Failed to fetch models: {e}"), true);
        }
    }
}

/// Try to resolve an API key from a channel's stored authentication.
/// First checks for a stored API key (CliProxyApi/Ollama/General),
/// then tries credentials to fetch a live token (NewApi/Sub2Api).
fn resolve_channel_api_key(
    app: &app::App,
    channel_id: &str,
    channel_type: &droidgear_core::channel::ChannelType,
    base_url: &str,
) -> Option<String> {
    // Try stored API key first
    if let Ok(Some(key)) =
        droidgear_core::channel::get_channel_api_key_for_home(&app.home_dir, channel_id)
    {
        if !key.is_empty() {
            return Some(key);
        }
    }

    // Try stored credentials
    if let Ok(Some((username, password))) =
        droidgear_core::channel::get_channel_credentials_for_home(&app.home_dir, channel_id)
    {
        if !password.is_empty() {
            match channel_type {
                droidgear_core::channel::ChannelType::NewApi
                | droidgear_core::channel::ChannelType::Sub2Api => {
                    // Token-based channel: fetch a live token from the API
                    match droidgear_core::channel::fetch_channel_tokens_blocking(
                        channel_type.clone(),
                        base_url,
                        &username,
                        &password,
                    ) {
                        Ok(tokens) => {
                            // Return the first active token's key
                            for t in &tokens {
                                if t.status == 1 && !t.key.is_empty() {
                                    return Some(t.key.clone());
                                }
                            }
                            // Fall back to first token if none active
                            tokens.first().map(|t| t.key.clone())
                        }
                        Err(_) => {
                            // Token fetch failed, try password as-is
                            Some(password)
                        }
                    }
                }
                _ => {
                    // API-key channel: password is the key
                    Some(password)
                }
            }
        } else {
            None
        }
    } else {
        None
    }
}

pub(super) fn run_confirm_action(
    app: &mut app::App,
    action: app::ConfirmAction,
) -> anyhow::Result<()> {
    match action {
        app::ConfirmAction::Quit => {
            app.should_quit = true;
            Ok(())
        }
        app::ConfirmAction::PathsResetKey { key } => {
            droidgear_core::paths::reset_config_path_for_home(&app.home_dir, &key)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::TrustedFolderDelete { path } => {
            droidgear_core::trusted_folders::remove_trusted_folder_for_home(&app.home_dir, &path)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::TrustedFoldersDelete { paths } => {
            droidgear_core::trusted_folders::remove_trusted_folders_for_home(&app.home_dir, &paths)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::ClaudeSettingsApply { name } => {
            droidgear_core::claude_settings_files::merge_settings_file_to_global_for_home(
                &app.home_dir,
                &name,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Merged into global", false);
            Ok(())
        }
        app::ConfirmAction::ClaudeSettingsDelete { name } => {
            droidgear_core::claude_settings_files::delete_settings_file_for_home(
                &app.home_dir,
                name,
            )
            .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::ClaudeSettingsDiscardDetail => {
            super::keys_claude::exit_claude_detail(app);
            Ok(())
        }
        app::ConfirmAction::CopilotApply { id } => {
            droidgear_core::copilot::apply_copilot_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Applied to config.env; restart Copilot to use it", false);
            Ok(())
        }
        app::ConfirmAction::CopilotDelete { id } => {
            droidgear_core::copilot::delete_copilot_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::CodexApply { id } => {
            droidgear_core::codex::apply_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Applied", false);
            Ok(())
        }
        app::ConfirmAction::CodexApplyConflict { id } => {
            // Save current auth as auto-backup first
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs().to_string())
                .unwrap_or_else(|_| "0".to_string());
            let backup_name = format!("auto-backup-{now}");
            let _ = droidgear_core::codex_auth_profiles::save_current_as_profile_for_home(
                &app.home_dir,
                &backup_name,
                &format!("Auto backup {}", now),
            );
            droidgear_core::codex::apply_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Applied (auth backed up)", false);
            Ok(())
        }
        app::ConfirmAction::CodexDelete { id } => {
            droidgear_core::codex::delete_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::CodexDeleteProvider {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            profile.providers.remove(&provider_id);
            if profile.model_provider == provider_id {
                let mut provider_ids = profile.providers.keys().cloned().collect::<Vec<String>>();
                provider_ids.sort_by_key(|a| a.to_lowercase());
                profile.model_provider = provider_ids
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "custom".to_string());
            }
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::OpenCodeApply { id } => {
            droidgear_core::opencode::apply_opencode_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Applied", false);
            Ok(())
        }
        app::ConfirmAction::OpenCodeDelete { id } => {
            droidgear_core::opencode::delete_opencode_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::OpenCodeDeleteProvider {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            profile.providers.remove(&provider_id);
            profile.auth.remove(&provider_id);
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::OpenCodeDeleteModel {
            profile_id,
            provider_id,
            model_id,
        } => {
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            if let Some(models) = provider.models.as_mut() {
                models.remove(&model_id);
                if models.is_empty() {
                    provider.models = None;
                }
            }
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::OpenClawApply { id } => {
            let profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &id)
                    .map_err(|e| anyhow::anyhow!("Failed to load profile: {e}"))?;
            droidgear_core::openclaw::apply_openclaw_profile_for_home(&app.home_dir, &profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Applied", false);
            Ok(())
        }
        app::ConfirmAction::OpenClawDelete { id } => {
            droidgear_core::openclaw::delete_openclaw_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::OpenClawDeleteProvider {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            profile.providers.remove(&provider_id);
            if let Some(ref default_model) = profile.default_model {
                if default_model.starts_with(&format!("{provider_id}/")) {
                    profile.default_model = None;
                }
            }
            if let Some(failovers) = profile.failover_models.as_mut() {
                failovers.retain(|r| !r.starts_with(&format!("{provider_id}/")));
                if failovers.is_empty() {
                    profile.failover_models = None;
                }
            }
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::OpenClawDeleteModel {
            profile_id,
            provider_id,
            model_index,
        } => {
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let removed_id = provider
                .models
                .get(model_index)
                .map(|m| m.id.clone())
                .unwrap_or_default();
            if model_index < provider.models.len() {
                provider.models.remove(model_index);
            }
            let model_ref = format!("{provider_id}/{removed_id}");
            if profile.default_model.as_deref() == Some(model_ref.as_str()) {
                profile.default_model = None;
            }
            if let Some(failovers) = profile.failover_models.as_mut() {
                failovers.retain(|r| r != &model_ref);
                if failovers.is_empty() {
                    profile.failover_models = None;
                }
            }
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::McpAddBaizhi => keys_mcp::save_baizhi_preset(app),
        app::ConfirmAction::McpToggle { name, disabled } => {
            droidgear_core::mcp::toggle_mcp_server_for_home(&app.home_dir, &name, disabled)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::McpDelete { name } => {
            droidgear_core::mcp::delete_mcp_server_for_home(&app.home_dir, &name)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::FactorySetDefaultModel { model_id } => {
            droidgear_core::factory_settings::save_default_model_for_home(&app.home_dir, &model_id)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::FactoryDeleteModel { index } => {
            let mut models =
                droidgear_core::factory_settings::load_custom_models_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;
            if index < models.len() {
                models.remove(index);
            }
            normalize_factory_models(&mut models);
            droidgear_core::factory_settings::save_custom_models_for_home(&app.home_dir, models)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::SessionDelete { path } => {
            droidgear_core::sessions::delete_session(&path).map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::CodexSessionDelete { path } => {
            droidgear_core::codex_sessions::delete_codex_session_for_home(&app.home_dir, &path)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::PiSessionDelete { path } => {
            droidgear_core::pi_sessions::delete_pi_session_for_home(&app.home_dir, &path)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::DshSessionDelete { path } => {
            droidgear_core::dsh_sessions::delete_dsh_session_for_home(&app.home_dir, &path)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::OmpSessionDelete { path } => {
            droidgear_core::omp_sessions::delete_omp_session_for_home(&app.home_dir, &path)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::SpecDelete { path } => {
            droidgear_core::specs::delete_spec_for_home(&app.home_dir, &path)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::ChannelDelete { id } => {
            let mut channels = droidgear_core::channel::load_channels_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            channels.retain(|c| c.id != id);
            droidgear_core::channel::save_channels_for_home(&app.home_dir, channels)
                .map_err(anyhow::Error::msg)?;
            droidgear_core::channel::delete_channel_credentials_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::OpenClawSubagentDelete { id } => {
            let mut subagents =
                droidgear_core::openclaw::read_openclaw_subagents_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;
            subagents.retain(|a| a.id != id);
            // Also remove from main's allowAgents
            if let Some(main) = subagents.iter_mut().find(|a| a.id == "main") {
                if let Some(ref mut sa) = main.subagents {
                    if let Some(ref mut allows) = sa.allow_agents {
                        allows.retain(|a| a != &id);
                    }
                }
            }
            droidgear_core::openclaw::save_openclaw_subagents_for_home(&app.home_dir, subagents)
                .map_err(anyhow::Error::msg)?;
            refresh_openclaw_subagents(app);
            Ok(())
        }
        app::ConfirmAction::OpenClawSubagentToggleAllow { id } => {
            let mut subagents =
                droidgear_core::openclaw::read_openclaw_subagents_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;
            let has_main = subagents.iter().any(|a| a.id == "main");
            if has_main {
                if let Some(main) = subagents.iter_mut().find(|a| a.id == "main") {
                    let sa = main.subagents.get_or_insert(
                        droidgear_core::openclaw::OpenClawSubAgentSubagentsConfig {
                            allow_agents: None,
                            max_concurrent: None,
                        },
                    );
                    let allows = sa.allow_agents.get_or_insert_with(Vec::new);
                    if allows.contains(&id) {
                        allows.retain(|a| a != &id);
                    } else {
                        allows.push(id);
                    }
                }
            } else {
                subagents.insert(
                    0,
                    droidgear_core::openclaw::OpenClawSubAgent {
                        id: "main".to_string(),
                        name: None,
                        identity: None,
                        model: None,
                        tools: None,
                        workspace: None,
                        subagents: Some(
                            droidgear_core::openclaw::OpenClawSubAgentSubagentsConfig {
                                allow_agents: Some(vec![id]),
                                max_concurrent: None,
                            },
                        ),
                    },
                );
            }
            droidgear_core::openclaw::save_openclaw_subagents_for_home(&app.home_dir, subagents)
                .map_err(anyhow::Error::msg)?;
            refresh_openclaw_subagents(app);
            Ok(())
        }
        app::ConfirmAction::PiApply { id } => {
            droidgear_core::pi::apply_pi_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Applied", false);
            Ok(())
        }
        app::ConfirmAction::PiClearDefaults => {
            droidgear_core::pi::clear_pi_settings_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Startup model selection cleared", false);
            Ok(())
        }
        app::ConfirmAction::PiLogoutSubscription { provider_id } => {
            droidgear_core::pi_subscriptions::logout_pi_subscription_for_home(
                &app.home_dir,
                &provider_id,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_pi_subscriptions(app);
            app.set_toast(format!("Signed out of {provider_id}"), false);
            Ok(())
        }
        app::ConfirmAction::PiDelete { id } => {
            droidgear_core::pi::delete_pi_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::PiDeleteProvider {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            profile.providers.remove(&provider_id);
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::PiDeleteModel {
            profile_id,
            provider_id,
            model_index,
        } => {
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            if model_index < provider.models.len() {
                provider.models.remove(model_index);
            }
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::OmpApply { id } => {
            let result = droidgear_core::omp::apply_omp_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            if result.warnings.is_empty() {
                app.set_toast("Applied", false);
            } else {
                // A role OMP cannot resolve aborts the next start with
                // "No default model selected", so surface it here.
                app.set_toast(
                    format!("Applied with warnings: {}", result.warnings.join(" · ")),
                    true,
                );
            }
            Ok(())
        }
        app::ConfirmAction::OmpDelete { id } => {
            droidgear_core::omp::delete_omp_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::OmpDeleteCustomProvider { provider_id } => {
            let reconcile = droidgear_core::omp::delete_omp_custom_provider_for_home(
                &app.home_dir,
                &provider_id,
            )
            .map_err(anyhow::Error::msg)?;
            report_omp_reconcile(app, &reconcile);
            refresh_omp_custom_providers(app);
            Ok(())
        }
        app::ConfirmAction::DshDeleteProvider { provider_id } => {
            droidgear_core::dsh::delete_dsh_provider_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
                &provider_id,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_dsh(app);
            Ok(())
        }
        app::ConfirmAction::DshDeleteModel {
            provider_id,
            model_index,
        } => {
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            if model_index < provider.models.len() {
                provider.models.remove(model_index);
            }
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            refresh_dsh(app);
            Ok(())
        }
        app::ConfirmAction::OmpTestAll => {
            let config = droidgear_core::omp::read_omp_current_config_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            if config.provider_models.is_empty() {
                app.set_toast("No providers found in models.db", true);
                return Ok(());
            }
            let mut results = Vec::new();
            for pm in &config.provider_models {
                match droidgear_core::omp::test_omp_provider_connection_for_home(
                    &app.home_dir,
                    &pm.provider_id,
                ) {
                    Ok(result) => {
                        if result.success {
                            results.push(format!(
                                "{}: OK ({}ms)",
                                result.provider_id, result.latency_ms
                            ));
                        } else {
                            results.push(format!(
                                "{}: FAILED - {}",
                                result.provider_id,
                                result.error.unwrap_or_else(|| "unknown error".to_string())
                            ));
                        }
                    }
                    Err(e) => {
                        results.push(format!("{}: ERROR - {e}", pm.provider_id));
                    }
                }
            }
            let summary = results.join("\n");
            app.set_toast(summary, false);
            Ok(())
        }
        app::ConfirmAction::HermesApply { id } => {
            droidgear_core::hermes::apply_hermes_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Applied", false);
            Ok(())
        }
        app::ConfirmAction::HermesDelete { id } => {
            droidgear_core::hermes::delete_hermes_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::HermesDeleteModel { id, model_index } => {
            let mut profile =
                droidgear_core::hermes::get_hermes_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            if model_index >= profile.models.len() {
                return Err(anyhow::anyhow!("Model config not found"));
            }
            profile.models.remove(model_index);
            droidgear_core::hermes::save_hermes_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            refresh_hermes_detail(app);
            app.hermes_model_index = app.hermes_model_index.min(
                app.hermes_detail
                    .as_ref()
                    .map(|p| p.models.len().saturating_sub(1))
                    .unwrap_or(0),
            );
            app.set_toast("Deleted", false);
            Ok(())
        }
        app::ConfirmAction::FactoryAuthDelete { name } => {
            droidgear_core::factory_auth_profiles::delete_profile_for_home(&app.home_dir, &name)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::FactoryAuthSwitch { name } => {
            droidgear_core::factory_auth_profiles::switch_profile_for_home(&app.home_dir, &name)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::CodexAuthSwitch { name } => {
            droidgear_core::codex_auth_profiles::switch_profile_for_home(&app.home_dir, &name)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::CodexAuthConflictSwitch { name } => {
            // Save current auth first, then switch
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs().to_string())
                .unwrap_or_else(|_| "0".to_string());
            let backup_name = format!("auto-backup-{now}");
            let _ = droidgear_core::codex_auth_profiles::save_current_as_profile_for_home(
                &app.home_dir,
                &backup_name,
                &format!("Auto backup {}", now),
            );
            droidgear_core::codex_auth_profiles::switch_profile_for_home(&app.home_dir, &name)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::CodexAuthDelete { name } => {
            droidgear_core::codex_auth_profiles::delete_profile_for_home(&app.home_dir, &name)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::CodexAuthOverwrite { name, label } => {
            droidgear_core::codex_auth_profiles::save_current_as_profile_for_home(
                &app.home_dir,
                &name,
                &label,
            )
            .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::ConfirmAction::MinimaxDeleteProvider { provider_id } => {
            let removed = droidgear_core::minimax::delete_minimax_provider_for_home(
                &app.home_dir,
                &provider_id,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_minimax(app);
            if removed {
                app.set_toast(format!("Deleted provider '{provider_id}'"), false);
            } else {
                app.set_toast(format!("Provider '{provider_id}' not found"), true);
            }
            Ok(())
        }
        app::ConfirmAction::MinimaxDeleteModel {
            provider_id,
            model_id,
        } => {
            update_minimax_draft(app, &provider_id, |provider| {
                provider.models.remove(&model_id);
            })?;
            Ok(())
        }
        app::ConfirmAction::AntigravityDeleteWorkspace { path } => {
            droidgear_core::antigravity::remove_antigravity_trusted_workspace_for_home(
                &app.home_dir,
                &path,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_antigravity_config(app);
            app.set_toast(format!("Removed workspace '{path}'"), false);
            Ok(())
        }
        app::ConfirmAction::AntigravityDeletePermission { bucket, rule } => {
            let mut cfg =
                droidgear_core::antigravity::read_antigravity_config_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;
            match bucket.as_str() {
                "allow" => cfg.cli.permissions.allow.retain(|r| r != &rule),
                "ask" => cfg.cli.permissions.ask.retain(|r| r != &rule),
                "deny" => cfg.cli.permissions.deny.retain(|r| r != &rule),
                _ => {}
            }
            droidgear_core::antigravity::save_antigravity_cli_settings_for_home(
                &app.home_dir,
                &cfg.cli,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_antigravity_config(app);
            app.set_toast(format!("Removed [{bucket}] rule"), false);
            Ok(())
        }
        app::ConfirmAction::AntigravityDeleteMcp { name } => {
            droidgear_core::antigravity_mcp::delete_antigravity_mcp_server_for_home(
                &app.home_dir,
                &name,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_antigravity_mcp(app);
            app.set_toast(format!("Deleted MCP server '{name}'"), false);
            Ok(())
        }
    }
}

pub(super) fn run_input_action(
    app: &mut app::App,
    action: app::InputAction,
    value: String,
) -> anyhow::Result<()> {
    let trimmed = value.trim();
    match action {
        app::InputAction::PathsSetKey { key } => {
            droidgear_core::paths::save_config_path_for_home(&app.home_dir, &key, trimmed)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::InputAction::TrustedFolderAdd => {
            droidgear_core::trusted_folders::add_trusted_folder_for_home(&app.home_dir, trimmed)
                .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::InputAction::ClaudeSettingsCreateFile => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("File name is required"));
            }
            // Copy the active file by default, matching the GUI's
            // copyFromActive default (true).
            droidgear_core::claude_settings_files::create_settings_file_for_home(
                &app.home_dir,
                trimmed.to_string(),
                true,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_claude(app);
            // Find the new file and activate it
            if let Some(idx) = app.claude_files.iter().position(|f| f.name == trimmed) {
                app.claude_index = idx;
                app.claude_detail_name = Some(trimmed.to_string());
                app.claude_detail_field_index = 0;
                app.claude_detail_dirty = false;
                app.screen = app::Screen::ClaudeSettingsDetail;
                refresh_claude_detail(app);
            }
            Ok(())
        }
        app::InputAction::ClaudeSettingsDuplicate { name } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("File name is required"));
            }
            droidgear_core::claude_settings_files::duplicate_settings_file_for_home(
                &app.home_dir,
                &name,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_claude(app);
            if let Some(idx) = app.claude_files.iter().position(|f| f.name == trimmed) {
                app.claude_index = idx;
            }
            Ok(())
        }
        app::InputAction::ClaudeSettingsEditField { field_index } => {
            let Some(ref mut json) = app.claude_detail_json else {
                return Ok(());
            };
            let obj = json.as_object_mut().unwrap();
            let was_mirroring = field_index == 2
                && obj
                    .get("env")
                    .and_then(|env| env.get("ANTHROPIC_MODEL"))
                    .and_then(|value| value.as_str())
                    .zip(
                        obj.get("env")
                            .and_then(|env| env.get("ANTHROPIC_DEFAULT_HAIKU_MODEL"))
                            .and_then(|value| value.as_str()),
                    )
                    .is_some_and(|(main, small)| !main.is_empty() && main == small);

            match field_index {
                0 | 1 | 2 | 4 => {
                    let env = obj
                        .entry("env".to_string())
                        .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
                    let env_obj = env.as_object_mut().unwrap();
                    match field_index {
                        0 => {
                            if trimmed.is_empty() {
                                env_obj.remove("ANTHROPIC_BASE_URL");
                            } else {
                                env_obj.insert(
                                    "ANTHROPIC_BASE_URL".to_string(),
                                    serde_json::Value::String(trimmed.to_string()),
                                );
                            }
                        }
                        1 => {
                            if trimmed.is_empty() {
                                env_obj.remove("ANTHROPIC_AUTH_TOKEN");
                            } else {
                                env_obj.insert(
                                    "ANTHROPIC_AUTH_TOKEN".to_string(),
                                    serde_json::Value::String(trimmed.to_string()),
                                );
                            }
                        }
                        2 => {
                            if trimmed.is_empty() {
                                env_obj.remove("ANTHROPIC_MODEL");
                            } else {
                                env_obj.insert(
                                    "ANTHROPIC_MODEL".to_string(),
                                    serde_json::Value::String(trimmed.to_string()),
                                );
                            }
                            if was_mirroring {
                                if trimmed.is_empty() {
                                    env_obj.remove("ANTHROPIC_DEFAULT_HAIKU_MODEL");
                                } else {
                                    env_obj.insert(
                                        "ANTHROPIC_DEFAULT_HAIKU_MODEL".to_string(),
                                        serde_json::Value::String(trimmed.to_string()),
                                    );
                                }
                            }
                        }
                        4 => {
                            if trimmed.is_empty() {
                                env_obj.remove("ANTHROPIC_DEFAULT_HAIKU_MODEL");
                            } else {
                                env_obj.insert(
                                    "ANTHROPIC_DEFAULT_HAIKU_MODEL".to_string(),
                                    serde_json::Value::String(trimmed.to_string()),
                                );
                            }
                        }
                        _ => unreachable!(),
                    }
                }
                10 => {
                    if let Ok(days) = trimmed.parse::<u64>() {
                        obj.insert(
                            "cleanupPeriodDays".to_string(),
                            serde_json::Value::Number(serde_json::Number::from(days)),
                        );
                    } else {
                        obj.remove("cleanupPeriodDays");
                    }
                }
                14 => {
                    // Root-level `autoCompactWindow`: empty removes the key so
                    // Claude Code uses the window tuned for the model. The
                    // value must be a whole token count in Claude Code's
                    // accepted 100K-1M range.
                    if trimmed.is_empty() {
                        obj.remove("autoCompactWindow");
                    } else {
                        let tokens = trimmed.parse::<u64>().map_err(|_| {
                            anyhow::Error::msg(
                                "Auto-compact window must be a whole number of tokens",
                            )
                        })?;
                        if !(100_000..=1_000_000).contains(&tokens) {
                            return Err(anyhow::Error::msg(
                                "Auto-compact window must be between 100000 and 1000000 tokens",
                            ));
                        }
                        obj.insert(
                            "autoCompactWindow".to_string(),
                            serde_json::Value::Number(serde_json::Number::from(tokens)),
                        );
                    }
                }
                _ => {}
            }
            app.claude_detail_dirty = true;
            Ok(())
        }
        app::InputAction::ClaudeSettingsImportApiKey { channel_id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("API key is required"));
            }
            let Some(channel) = app.channels.iter().find(|c| c.id == channel_id).cloned() else {
                app.set_toast("Channel not found", true);
                return Ok(());
            };
            droidgear_core::channel::save_channel_api_key_for_home(
                &app.home_dir,
                &channel.id,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            claude_import_fetch_models(app, &channel, trimmed);
            Ok(())
        }
        app::InputAction::CopilotImportApiKey {
            profile_id,
            channel,
        } => super::copilot_import::enter_api_key(app, profile_id, channel, value),
        app::InputAction::CopilotCreateProfile => {
            let profile = droidgear_core::copilot::CopilotProfile {
                id: uuid::Uuid::new_v4().to_string(),
                name: trimmed.to_string(),
                description: None,
                created_at: String::new(),
                updated_at: String::new(),
                use_official_auth: false,
                base_url: None,
                provider_type: Some("openai".to_string()),
                api_key: None,
                model: None,
                max_prompt_tokens: None,
                max_output_tokens: None,
            };
            droidgear_core::copilot::save_copilot_profile_for_home(&app.home_dir, profile.clone())
                .map_err(anyhow::Error::msg)?;
            refresh_copilot(app);
            app.copilot_index = app
                .copilot_profiles
                .iter()
                .position(|item| item.id == profile.id)
                .unwrap_or(0);
            app.set_toast(
                "Created; press e to edit provider and model settings",
                false,
            );
            Ok(())
        }
        app::InputAction::CopilotDuplicate { id } => {
            let profile = droidgear_core::copilot::duplicate_copilot_profile_for_home(
                &app.home_dir,
                &id,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_copilot(app);
            app.copilot_index = app
                .copilot_profiles
                .iter()
                .position(|item| item.id == profile.id)
                .unwrap_or(0);
            Ok(())
        }
        app::InputAction::CodexCreateProfile => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }

            let before = droidgear_core::codex::list_codex_profiles_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let before_ids = before
                .iter()
                .map(|p| p.id.clone())
                .collect::<std::collections::HashSet<String>>();

            let mut providers = std::collections::HashMap::new();
            providers.insert(
                "custom".to_string(),
                droidgear_core::codex::CodexProviderConfig {
                    name: Some("Custom Provider".to_string()),
                    base_url: None,
                    wire_api: Some("responses".to_string()),
                    requires_openai_auth: Some(false),
                    env_key: None,
                    env_key_instructions: None,
                    http_headers: None,
                    query_params: None,
                    model: Some("gpt-5.2".to_string()),
                    model_reasoning_effort: Some("high".to_string()),
                    model_context_window: None,
                    model_auto_compact_token_limit: None,
                    api_key: Some(String::new()),
                },
            );

            let profile = droidgear_core::codex::CodexProfile {
                id: String::new(),
                name: trimmed.to_string(),
                description: None,
                created_at: String::new(),
                updated_at: String::new(),
                providers,
                model_provider: "custom".to_string(),
                model: "gpt-5.2".to_string(),
                model_reasoning_effort: Some("high".to_string()),
                api_key: Some(String::new()),
                api_key_model_discovery: false,
                auth_profile_name: None,
            };

            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;

            refresh_codex(app);
            if let Some((idx, p)) = app
                .codex_profiles
                .iter()
                .enumerate()
                .find(|(_, p)| !before_ids.contains(&p.id))
            {
                app.codex_index = idx;
                app.codex_detail_id = Some(p.id.clone());
                app.codex_detail_focus = app::CodexDetailFocus::Fields;
                app.codex_detail_field_index = 0;
                app.codex_detail_provider_index = 0;
                app.screen = app::Screen::CodexProfile;
                refresh_codex_detail(app);
            }

            Ok(())
        }
        app::InputAction::CodexDuplicate { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            let new_profile = droidgear_core::codex::duplicate_codex_profile_for_home(
                &app.home_dir,
                &id,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_codex(app);
            if let Some(idx) = app
                .codex_profiles
                .iter()
                .position(|p| p.id == new_profile.id)
            {
                app.codex_index = idx;
            }
            Ok(())
        }
        app::InputAction::CodexSetProfileName { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            let mut profile = droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            profile.name = trimmed.to_string();
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::CodexSetProfileDescription { id } => {
            let mut profile = droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            profile.description = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::CodexSetProfileModel { id } => {
            let mut profile = droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            profile.model = trimmed.to_string();
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::CodexSetProfileApiKey { id } => {
            let mut profile = droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            profile.api_key = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::CodexAddProvider { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Provider id is required"));
            }
            let mut profile = droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            if profile.providers.contains_key(trimmed) {
                return Err(anyhow::Error::msg("Provider already exists"));
            }

            profile.providers.insert(
                trimmed.to_string(),
                droidgear_core::codex::CodexProviderConfig {
                    name: None,
                    base_url: None,
                    wire_api: Some("responses".to_string()),
                    requires_openai_auth: Some(false),
                    env_key: None,
                    env_key_instructions: None,
                    http_headers: None,
                    query_params: None,
                    model: None,
                    model_reasoning_effort: Some("high".to_string()),
                    model_context_window: None,
                    model_auto_compact_token_limit: None,
                    api_key: None,
                },
            );

            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;

            app.codex_provider_id = Some(trimmed.to_string());
            app.codex_provider_field_index = 0;
            app.screen = app::Screen::CodexProvider;
            refresh_codex_detail(app);
            Ok(())
        }
        app::InputAction::CodexSetProviderName {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.name = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::CodexSetProviderBaseUrl {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.base_url = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::CodexSetProviderApiKey {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.api_key = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::CodexSetProviderModel {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.model = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::CodexSetProviderContextWindow {
            profile_id,
            provider_id,
        } => {
            let value = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid context window"))?,
                )
            };
            let mut profile =
                droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.model_context_window = value;
            // Linked tier: entering a preset context window also selects the
            // matching auto-compact preset (still editable on its own).
            let linked_compact = match provider.model_context_window {
                Some(272_000) => Some(250_000),
                Some(1_000_000) => Some(900_000),
                _ => None,
            };
            if let Some(limit) = linked_compact {
                provider.model_auto_compact_token_limit = Some(limit);
            }
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::CodexSetProviderAutoCompactLimit {
            profile_id,
            provider_id,
        } => {
            let value = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid auto-compact token limit"))?,
                )
            };
            let mut profile =
                droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.model_auto_compact_token_limit = value;
            droidgear_core::codex::save_codex_profile_for_home_and_apply_if_active(
                &app.home_dir,
                profile,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenCodeCreateProfile => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }

            let before = droidgear_core::opencode::list_opencode_profiles_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let before_ids = before
                .iter()
                .map(|p| p.id.clone())
                .collect::<std::collections::HashSet<String>>();

            let profile = droidgear_core::opencode::OpenCodeProfile {
                id: String::new(),
                name: trimmed.to_string(),
                description: None,
                created_at: String::new(),
                updated_at: String::new(),
                providers: std::collections::HashMap::new(),
                auth: std::collections::HashMap::new(),
            };
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;

            refresh_opencode(app);
            if let Some((idx, p)) = app
                .opencode_profiles
                .iter()
                .enumerate()
                .find(|(_, p)| !before_ids.contains(&p.id))
            {
                app.opencode_index = idx;
                app.opencode_detail_id = Some(p.id.clone());
                app.opencode_detail_focus = app::CodexDetailFocus::Fields;
                app.opencode_detail_field_index = 0;
                app.opencode_detail_provider_index = 0;
                app.opencode_provider_id = None;
                app.opencode_provider_focus = app::CodexDetailFocus::Fields;
                app.opencode_provider_field_index = 0;
                app.opencode_provider_model_index = 0;
                app.opencode_model_id = None;
                app.opencode_model_field_index = 0;
                app.screen = app::Screen::OpenCodeProfile;
                refresh_opencode_detail(app);
            }

            Ok(())
        }
        app::InputAction::OpenCodeDuplicate { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            let new_profile = droidgear_core::opencode::duplicate_opencode_profile_for_home(
                &app.home_dir,
                &id,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_opencode(app);
            if let Some(idx) = app
                .opencode_profiles
                .iter()
                .position(|p| p.id == new_profile.id)
            {
                app.opencode_index = idx;
            }
            Ok(())
        }
        app::InputAction::OpenCodeSetProfileName { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            profile.name = trimmed.to_string();
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenCodeSetProfileDescription { id } => {
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            profile.description = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenCodeAddProvider { profile_id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Provider id is required"));
            }
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            if profile.providers.contains_key(trimmed) {
                return Err(anyhow::Error::msg("Provider already exists"));
            }
            profile.providers.insert(
                trimmed.to_string(),
                droidgear_core::opencode::OpenCodeProviderConfig {
                    npm: None,
                    name: None,
                    options: Some(droidgear_core::opencode::OpenCodeProviderOptions::default()),
                    models: None,
                },
            );
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;

            app.opencode_provider_id = Some(trimmed.to_string());
            app.opencode_provider_focus = app::CodexDetailFocus::Fields;
            app.opencode_provider_field_index = 0;
            app.opencode_provider_model_index = 0;
            app.opencode_model_id = None;
            app.opencode_model_field_index = 0;
            app.screen = app::Screen::OpenCodeProvider;
            refresh_opencode_detail(app);
            Ok(())
        }
        app::InputAction::OpenCodeSetProviderName {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.name = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenCodeSetProviderNpm {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.npm = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenCodeSetProviderBaseUrl {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let options = provider
                .options
                .get_or_insert_with(droidgear_core::opencode::OpenCodeProviderOptions::default);
            options.base_url = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenCodeSetProviderApiKey {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            if trimmed.is_empty() {
                profile.auth.remove(&provider_id);
            } else {
                profile.auth.insert(
                    provider_id,
                    serde_json::json!({
                        "type": "api",
                        "key": trimmed,
                    }),
                );
            }
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenCodeSetProviderTimeout {
            profile_id,
            provider_id,
        } => {
            let timeout = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid timeout"))?,
                )
            };

            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let options = provider
                .options
                .get_or_insert_with(droidgear_core::opencode::OpenCodeProviderOptions::default);
            options.timeout = timeout;
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenCodeAddModel {
            profile_id,
            provider_id,
        } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Model id is required"));
            }
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let models = provider
                .models
                .get_or_insert_with(std::collections::HashMap::new);
            if models.contains_key(trimmed) {
                return Err(anyhow::Error::msg("Model already exists"));
            }
            models.insert(
                trimmed.to_string(),
                droidgear_core::opencode::OpenCodeModelConfig::default(),
            );
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;

            app.opencode_model_id = Some(trimmed.to_string());
            app.opencode_model_field_index = 0;
            app.screen = app::Screen::OpenCodeModel;
            refresh_opencode_detail(app);
            Ok(())
        }
        app::InputAction::OpenCodeSetModelName {
            profile_id,
            provider_id,
            model_id,
        } => {
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(models) = provider.models.as_mut() else {
                return Err(anyhow::Error::msg("No models configured"));
            };
            let Some(model) = models.get_mut(&model_id) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.name = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenCodeSetModelContextLimit {
            profile_id,
            provider_id,
            model_id,
        } => {
            let context = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid context limit"))?,
                )
            };
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(models) = provider.models.as_mut() else {
                return Err(anyhow::Error::msg("No models configured"));
            };
            let Some(model) = models.get_mut(&model_id) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            let limit = model
                .limit
                .get_or_insert_with(droidgear_core::opencode::OpenCodeModelLimit::default);
            limit.context = context;
            if limit.context.is_none() && limit.output.is_none() {
                model.limit = None;
            }
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenCodeSetModelOutputLimit {
            profile_id,
            provider_id,
            model_id,
        } => {
            let output = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid output limit"))?,
                )
            };
            let mut profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(models) = provider.models.as_mut() else {
                return Err(anyhow::Error::msg("No models configured"));
            };
            let Some(model) = models.get_mut(&model_id) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            let limit = model
                .limit
                .get_or_insert_with(droidgear_core::opencode::OpenCodeModelLimit::default);
            limit.output = output;
            if limit.context.is_none() && limit.output.is_none() {
                model.limit = None;
            }
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenClawCreateProfile => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }

            let before = droidgear_core::openclaw::list_openclaw_profiles_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let before_ids = before
                .iter()
                .map(|p| p.id.clone())
                .collect::<std::collections::HashSet<String>>();

            let profile = droidgear_core::openclaw::OpenClawProfile {
                id: String::new(),
                name: trimmed.to_string(),
                description: None,
                created_at: String::new(),
                updated_at: String::new(),
                default_model: None,
                failover_models: None,
                providers: std::collections::HashMap::new(),
                block_streaming_config: None,
            };
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;

            refresh_openclaw(app);
            if let Some((idx, p)) = app
                .openclaw_profiles
                .iter()
                .enumerate()
                .find(|(_, p)| !before_ids.contains(&p.id))
            {
                app.openclaw_index = idx;
                app.openclaw_detail_id = Some(p.id.clone());
                app.openclaw_detail_focus = app::OpenClawProfileFocus::Fields;
                app.openclaw_detail_field_index = 0;
                app.openclaw_detail_failover_index = 0;
                app.openclaw_detail_provider_index = 0;
                app.openclaw_provider_id = None;
                app.openclaw_provider_focus = app::CodexDetailFocus::Fields;
                app.openclaw_provider_field_index = 0;
                app.openclaw_provider_model_index = 0;
                app.openclaw_model_field_index = 0;
                app.openclaw_helpers_field_index = 0;
                app.screen = app::Screen::OpenClawProfile;
                refresh_openclaw_detail(app);
            }

            Ok(())
        }
        app::InputAction::OpenClawDuplicate { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            let new_profile = droidgear_core::openclaw::duplicate_openclaw_profile_for_home(
                &app.home_dir,
                &id,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_openclaw(app);
            if let Some(idx) = app
                .openclaw_profiles
                .iter()
                .position(|p| p.id == new_profile.id)
            {
                app.openclaw_index = idx;
            }
            Ok(())
        }
        app::InputAction::OpenClawSetProfileName { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            profile.name = trimmed.to_string();
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenClawSetProfileDescription { id } => {
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            profile.description = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenClawAddProvider { profile_id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Provider id is required"));
            }
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            if profile.providers.contains_key(trimmed) {
                return Err(anyhow::Error::msg("Provider already exists"));
            }
            profile.providers.insert(
                trimmed.to_string(),
                droidgear_core::openclaw::OpenClawProviderConfig {
                    base_url: None,
                    api_key: None,
                    api: Some("openai-completions".to_string()),
                    models: Vec::new(),
                },
            );
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;

            app.openclaw_provider_id = Some(trimmed.to_string());
            app.openclaw_provider_focus = app::CodexDetailFocus::Fields;
            app.openclaw_provider_field_index = 0;
            app.openclaw_provider_model_index = 0;
            app.openclaw_model_field_index = 0;
            app.screen = app::Screen::OpenClawProvider;
            refresh_openclaw_detail(app);
            Ok(())
        }
        app::InputAction::OpenClawSetProviderBaseUrl {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.base_url = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenClawSetProviderApiKey {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.api_key = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenClawAddModel {
            profile_id,
            provider_id,
        } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Model id is required"));
            }
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let new_index = provider.models.len();
            provider
                .models
                .push(droidgear_core::openclaw::OpenClawModel {
                    id: trimmed.to_string(),
                    name: None,
                    reasoning: true,
                    input: vec!["text".to_string(), "image".to_string()],
                    context_window: Some(200000),
                    max_tokens: Some(8192),
                });
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.openclaw_provider_id = Some(provider_id);
            app.openclaw_provider_model_index = new_index;
            app.openclaw_model_field_index = 0;
            app.screen = app::Screen::OpenClawModel;
            refresh_openclaw_detail(app);
            Ok(())
        }
        app::InputAction::OpenClawSetModelId {
            profile_id,
            provider_id,
            model_index,
        } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Model id is required"));
            }
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.id = trimmed.to_string();
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenClawSetModelName {
            profile_id,
            provider_id,
            model_index,
        } => {
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.name = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenClawSetModelContextWindow {
            profile_id,
            provider_id,
            model_index,
        } => {
            let context_window = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid context window"))?,
                )
            };
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.context_window = context_window;
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenClawSetModelMaxTokens {
            profile_id,
            provider_id,
            model_index,
        } => {
            let max_tokens = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid max tokens"))?,
                )
            };
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.max_tokens = max_tokens;
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenClawSetBlockStreamingMinChars { profile_id } => {
            let min_chars = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid min chars"))?,
                )
            };
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let cfg = profile.block_streaming_config.get_or_insert({
                droidgear_core::openclaw::BlockStreamingConfig {
                    block_streaming_default: None,
                    block_streaming_break: None,
                    block_streaming_chunk: None,
                    block_streaming_coalesce: None,
                    telegram_channel: None,
                }
            });
            let chunk = cfg.block_streaming_chunk.get_or_insert({
                droidgear_core::openclaw::BlockStreamingChunk {
                    min_chars: None,
                    max_chars: None,
                }
            });
            chunk.min_chars = min_chars;
            if chunk.min_chars.is_none() && chunk.max_chars.is_none() {
                cfg.block_streaming_chunk = None;
            }
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenClawSetBlockStreamingMaxChars { profile_id } => {
            let max_chars = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid max chars"))?,
                )
            };
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let cfg = profile.block_streaming_config.get_or_insert({
                droidgear_core::openclaw::BlockStreamingConfig {
                    block_streaming_default: None,
                    block_streaming_break: None,
                    block_streaming_chunk: None,
                    block_streaming_coalesce: None,
                    telegram_channel: None,
                }
            });
            let chunk = cfg.block_streaming_chunk.get_or_insert({
                droidgear_core::openclaw::BlockStreamingChunk {
                    min_chars: None,
                    max_chars: None,
                }
            });
            chunk.max_chars = max_chars;
            if chunk.min_chars.is_none() && chunk.max_chars.is_none() {
                cfg.block_streaming_chunk = None;
            }
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OpenClawSetBlockStreamingIdleMs { profile_id } => {
            let idle_ms = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid idle ms"))?,
                )
            };
            let mut profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let cfg = profile.block_streaming_config.get_or_insert({
                droidgear_core::openclaw::BlockStreamingConfig {
                    block_streaming_default: None,
                    block_streaming_break: None,
                    block_streaming_chunk: None,
                    block_streaming_coalesce: None,
                    telegram_channel: None,
                }
            });
            let coalesce = cfg.block_streaming_coalesce.get_or_insert({
                droidgear_core::openclaw::BlockStreamingCoalesce { idle_ms: None }
            });
            coalesce.idle_ms = idle_ms;
            if coalesce.idle_ms.is_none() {
                cfg.block_streaming_coalesce = None;
            }
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::FactoryDraftSetBaseUrl => {
            if let Some(draft) = app.factory_draft.as_mut() {
                draft.base_url = value;
            }
            Ok(())
        }
        app::InputAction::FactoryDraftSetApiKey => {
            if let Some(draft) = app.factory_draft.as_mut() {
                draft.api_key = value;
            }
            Ok(())
        }
        app::InputAction::FactoryDraftSetModel => {
            if let Some(draft) = app.factory_draft.as_mut() {
                draft.model = value;
            }
            Ok(())
        }
        app::InputAction::FactoryDraftSetDisplayName => {
            if let Some(draft) = app.factory_draft.as_mut() {
                draft.display_name = (!trimmed.is_empty()).then(|| trimmed.to_string());
            }
            Ok(())
        }
        app::InputAction::FactoryDraftSetMaxOutputTokens => {
            let tokens = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid max output tokens"))?,
                )
            };
            if let Some(draft) = app.factory_draft.as_mut() {
                draft.max_output_tokens = tokens;
            }
            Ok(())
        }
        app::InputAction::FactoryDraftSetExtraArgs => {
            if let Some(draft) = app.factory_draft.as_mut() {
                if trimmed.is_empty() {
                    draft.extra_args = None;
                } else {
                    let parsed: std::collections::HashMap<String, serde_json::Value> =
                        serde_json::from_str(trimmed)
                            .map_err(|e| anyhow::Error::msg(format!("Invalid JSON: {e}")))?;
                    draft.extra_args = Some(parsed);
                }
            }
            Ok(())
        }
        app::InputAction::FactoryDraftSetExtraHeaders => {
            if let Some(draft) = app.factory_draft.as_mut() {
                if trimmed.is_empty() {
                    draft.extra_headers = None;
                } else {
                    let parsed: std::collections::HashMap<String, String> =
                        serde_json::from_str(trimmed)
                            .map_err(|e| anyhow::Error::msg(format!("Invalid JSON: {e}")))?;
                    draft.extra_headers = Some(parsed);
                }
            }
            Ok(())
        }
        app::InputAction::McpCreateServer => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Server name is required"));
            }
            app.mcp_edit_original_name = None;
            app.mcp_edit_draft = Some(droidgear_core::mcp::McpServer {
                name: trimmed.to_string(),
                config: droidgear_core::mcp::McpServerConfig {
                    server_type: droidgear_core::mcp::McpServerType::Stdio,
                    disabled: false,
                    command: None,
                    args: None,
                    env: None,
                    url: None,
                    headers: None,
                },
            });
            app.mcp_edit_field_index = 0;
            app.mcp_args_index = 0;
            app.mcp_kv_index = 0;
            app.screen = app::Screen::McpServer;
            Ok(())
        }
        app::InputAction::McpDraftSetName => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Server name is required"));
            }
            if let Some(server) = app.mcp_edit_draft.as_mut() {
                server.name = trimmed.to_string();
            }
            Ok(())
        }
        app::InputAction::McpDraftSetCommand => {
            if let Some(server) = app.mcp_edit_draft.as_mut() {
                server.config.command = (!trimmed.is_empty()).then(|| trimmed.to_string());
            }
            Ok(())
        }
        app::InputAction::McpDraftSetUrl => {
            if let Some(server) = app.mcp_edit_draft.as_mut() {
                server.config.url = (!trimmed.is_empty()).then(|| trimmed.to_string());
            }
            Ok(())
        }
        app::InputAction::McpArgsAdd => {
            if trimmed.is_empty() {
                return Ok(());
            }
            if let Some(server) = app.mcp_edit_draft.as_mut() {
                let args = server.config.args.get_or_insert_with(Vec::new);
                args.push(trimmed.to_string());
            }
            Ok(())
        }
        app::InputAction::McpArgsEdit { index } => {
            if let Some(server) = app.mcp_edit_draft.as_mut() {
                if let Some(args) = server.config.args.as_mut() {
                    if index < args.len() {
                        if trimmed.is_empty() {
                            args.remove(index);
                        } else {
                            args[index] = trimmed.to_string();
                        }
                    }
                    if args.is_empty() {
                        server.config.args = None;
                    }
                }
            }
            Ok(())
        }
        app::InputAction::McpKeyValueAdd { mode } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("key=value is required"));
            }
            let (k, v) = trimmed.split_once('=').unwrap_or((trimmed, ""));
            let key = k.trim();
            if key.is_empty() {
                return Err(anyhow::Error::msg("Key is required"));
            }
            let value = v.trim().to_string();

            if let Some(server) = app.mcp_edit_draft.as_mut() {
                match mode {
                    app::McpKeyValuesMode::Env => {
                        let env = server
                            .config
                            .env
                            .get_or_insert_with(std::collections::HashMap::new);
                        env.insert(key.to_string(), value);
                    }
                    app::McpKeyValuesMode::Headers => {
                        let headers = server
                            .config
                            .headers
                            .get_or_insert_with(std::collections::HashMap::new);
                        headers.insert(key.to_string(), value);
                    }
                }
            }
            Ok(())
        }
        app::InputAction::McpKeyValueEdit { mode, index } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("key=value is required"));
            }
            let (k, v) = trimmed.split_once('=').unwrap_or((trimmed, ""));
            let key = k.trim();
            if key.is_empty() {
                return Err(anyhow::Error::msg("Key is required"));
            }
            let value = v.trim().to_string();

            if let Some(server) = app.mcp_edit_draft.as_mut() {
                match mode {
                    app::McpKeyValuesMode::Env => {
                        let Some(env) = server.config.env.as_mut() else {
                            return Ok(());
                        };
                        let mut keys: Vec<String> = env.keys().cloned().collect();
                        keys.sort_by_key(|a| a.to_lowercase());
                        let Some(old_key) = keys.get(index).cloned() else {
                            return Ok(());
                        };
                        env.remove(&old_key);
                        env.insert(key.to_string(), value);
                        if env.is_empty() {
                            server.config.env = None;
                        }
                    }
                    app::McpKeyValuesMode::Headers => {
                        let Some(headers) = server.config.headers.as_mut() else {
                            return Ok(());
                        };
                        let mut keys: Vec<String> = headers.keys().cloned().collect();
                        keys.sort_by_key(|a| a.to_lowercase());
                        let Some(old_key) = keys.get(index).cloned() else {
                            return Ok(());
                        };
                        headers.remove(&old_key);
                        headers.insert(key.to_string(), value);
                        if headers.is_empty() {
                            server.config.headers = None;
                        }
                    }
                }
            }
            Ok(())
        }
        app::InputAction::ChannelsDraftSetName => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Name is required"));
            }
            if let Some(channel) = app.channels_edit_draft.as_mut() {
                channel.name = value;
            }
            Ok(())
        }
        app::InputAction::ChannelsDraftSetBaseUrl => {
            if let Some(channel) = app.channels_edit_draft.as_mut() {
                channel.base_url = value;
            }
            Ok(())
        }
        app::InputAction::ChannelsDraftSetUsername => {
            app.channels_edit_username = value;
            Ok(())
        }
        app::InputAction::ChannelsDraftSetPassword => {
            app.channels_edit_password = value;
            Ok(())
        }
        app::InputAction::ChannelsDraftSetApiKey => {
            app.channels_edit_api_key = value;
            Ok(())
        }
        app::InputAction::OpenClawSubagentCreate => {
            let id = value.trim().to_string();
            if id.is_empty() {
                return Ok(());
            }
            let mut subagents =
                droidgear_core::openclaw::read_openclaw_subagents_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;
            if subagents.iter().any(|a| a.id == id) {
                app.set_toast(format!("Subagent '{}' already exists", id), true);
                return Ok(());
            }
            let agent = droidgear_core::openclaw::OpenClawSubAgent {
                id: id.clone(),
                name: None,
                identity: Some(droidgear_core::openclaw::OpenClawSubAgentIdentity {
                    emoji: Some("💻".to_string()),
                    name: None,
                }),
                model: None,
                tools: Some(droidgear_core::openclaw::OpenClawSubAgentTools {
                    profile: Some("full".to_string()),
                }),
                workspace: None,
                subagents: None,
            };
            subagents.push(agent);
            // Auto-add to main's allowAgents
            if let Some(main) = subagents.iter_mut().find(|a| a.id == "main") {
                let sa = main.subagents.get_or_insert(
                    droidgear_core::openclaw::OpenClawSubAgentSubagentsConfig {
                        allow_agents: None,
                        max_concurrent: None,
                    },
                );
                let allows = sa.allow_agents.get_or_insert_with(Vec::new);
                if !allows.contains(&id) {
                    allows.push(id);
                }
            }
            droidgear_core::openclaw::save_openclaw_subagents_for_home(&app.home_dir, subagents)
                .map_err(anyhow::Error::msg)?;
            refresh_openclaw_subagents(app);
            Ok(())
        }
        app::InputAction::OpenClawSubagentSetName { id } => {
            openclaw_update_subagent(app, &id, |agent| {
                agent.name = if value.trim().is_empty() {
                    None
                } else {
                    Some(value.trim().to_string())
                };
            })
        }
        app::InputAction::OpenClawSubagentSetEmoji { id } => {
            openclaw_update_subagent(app, &id, |agent| {
                let emoji = if value.trim().is_empty() {
                    None
                } else {
                    Some(value.trim().to_string())
                };
                let identity = agent.identity.get_or_insert(
                    droidgear_core::openclaw::OpenClawSubAgentIdentity {
                        emoji: None,
                        name: None,
                    },
                );
                identity.emoji = emoji;
            })
        }
        app::InputAction::OpenClawSubagentSetPrimaryModel { id } => {
            openclaw_update_subagent(app, &id, |agent| {
                let primary = if value.trim().is_empty() {
                    None
                } else {
                    Some(value.trim().to_string())
                };
                let model =
                    agent
                        .model
                        .get_or_insert(droidgear_core::openclaw::OpenClawSubAgentModel {
                            primary: None,
                            fallbacks: None,
                        });
                model.primary = primary;
            })
        }
        app::InputAction::OpenClawSubagentSetWorkspace { id } => {
            openclaw_update_subagent(app, &id, |agent| {
                agent.workspace = if value.trim().is_empty() {
                    None
                } else {
                    Some(value.trim().to_string())
                };
            })
        }
        app::InputAction::HermesCreateProfile => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }

            let before = droidgear_core::hermes::list_hermes_profiles_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let before_ids = before
                .iter()
                .map(|p| p.id.clone())
                .collect::<std::collections::HashSet<String>>();

            let profile = droidgear_core::hermes::HermesProfile {
                id: String::new(),
                name: trimmed.to_string(),
                description: None,
                created_at: String::new(),
                updated_at: String::new(),
                models: vec![droidgear_core::hermes::HermesModelConfig {
                    name: None,
                    default: None,
                    provider: None,
                    base_url: None,
                    api_key: None,
                    is_default: true,
                }],
                reasoning_effort: None,
            };

            droidgear_core::hermes::save_hermes_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;

            refresh_hermes(app);
            if let Some((idx, p)) = app
                .hermes_profiles
                .iter()
                .enumerate()
                .find(|(_, p)| !before_ids.contains(&p.id))
            {
                app.hermes_index = idx;
                app.hermes_detail_id = Some(p.id.clone());
                app.hermes_detail_field_index = 0;
                app.screen = app::Screen::HermesProfile;
                refresh_hermes_detail(app);
            }

            Ok(())
        }
        app::InputAction::HermesDuplicate { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            let new_profile = droidgear_core::hermes::duplicate_hermes_profile_for_home(
                &app.home_dir,
                &id,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_hermes(app);
            if let Some(idx) = app
                .hermes_profiles
                .iter()
                .position(|p| p.id == new_profile.id)
            {
                app.hermes_index = idx;
            }
            Ok(())
        }
        app::InputAction::HermesSetProfileName { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            let mut profile =
                droidgear_core::hermes::get_hermes_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            profile.name = trimmed.to_string();
            droidgear_core::hermes::save_hermes_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::HermesSetProfileDescription { id } => {
            let mut profile =
                droidgear_core::hermes::get_hermes_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            profile.description = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::hermes::save_hermes_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::HermesSetModelName { id, model_index } => {
            let mut profile =
                droidgear_core::hermes::get_hermes_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let entry = profile
                .models
                .get_mut(model_index)
                .ok_or_else(|| anyhow::anyhow!("Model config not found"))?;
            entry.name = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::hermes::save_hermes_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::HermesSetModelDefault { id, model_index } => {
            let mut profile =
                droidgear_core::hermes::get_hermes_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let entry = profile
                .models
                .get_mut(model_index)
                .ok_or_else(|| anyhow::anyhow!("Model config not found"))?;
            entry.default = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::hermes::save_hermes_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::HermesSetModelProvider { id, model_index } => {
            let mut profile =
                droidgear_core::hermes::get_hermes_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let entry = profile
                .models
                .get_mut(model_index)
                .ok_or_else(|| anyhow::anyhow!("Model config not found"))?;
            entry.provider = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::hermes::save_hermes_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::HermesSetModelBaseUrl { id, model_index } => {
            let mut profile =
                droidgear_core::hermes::get_hermes_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let entry = profile
                .models
                .get_mut(model_index)
                .ok_or_else(|| anyhow::anyhow!("Model config not found"))?;
            entry.base_url = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::hermes::save_hermes_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::HermesSetModelApiKey { id, model_index } => {
            let mut profile =
                droidgear_core::hermes::get_hermes_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let entry = profile
                .models
                .get_mut(model_index)
                .ok_or_else(|| anyhow::anyhow!("Model config not found"))?;
            entry.api_key = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::hermes::save_hermes_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiImportSetApiKey {
            profile_id,
            provider_id,
        } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("API key is required"));
            }
            let base_url = app.pi_import_pending_base_url.take();
            let _channel_id = app.pi_import_pending_channel_id.take();
            let Some(base_url) = base_url else {
                return Err(anyhow::anyhow!("No pending channel import"));
            };

            // Fetch models from the channel
            let models =
                droidgear_core::channel::fetch_models_by_api_key_blocking(&base_url, trimmed, None)
                    .map_err(|e| anyhow::anyhow!("{}", e))?;

            // Store models and show MultiSelect
            app.pi_import_pending_models = Some(models.clone());
            app.pi_import_pending_api_key = Some(trimmed.to_string());
            let selected_bools: Vec<bool> = vec![true; models.len()];
            app.pending_multi_selected = Some(selected_bools.clone());

            let options: Vec<String> = models.iter().map(|m| m.id.clone()).collect();
            app.modal = Some(app::Modal::MultiSelect {
                title: "Select models to import (Tab/c: confirm)".to_string(),
                options,
                selected: selected_bools,
                index: 0,
                action: app::SelectAction::PiImportToggleModel {
                    profile_id,
                    provider_id,
                },
            });
            Ok(())
        }
        app::InputAction::HermesImportSetApiKey { id, model_index } => {
            // Complete the "import from channel" flow: apply stored base_url/provider/name + entered api_key
            let base_url = app.hermes_import_pending_base_url.take();
            let provider = app.hermes_import_pending_provider.take();
            let name = app.hermes_import_pending_name.take();
            let mut profile =
                droidgear_core::hermes::get_hermes_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let entry = profile
                .models
                .get_mut(model_index)
                .ok_or_else(|| anyhow::anyhow!("Model config not found"))?;
            entry.name = name.filter(|n| !n.trim().is_empty());
            entry.base_url = base_url;
            entry.provider = provider;
            entry.api_key = (!trimmed.is_empty()).then(|| trimmed.to_string());
            // 导入的条目设为默认
            for (i, m) in profile.models.iter_mut().enumerate() {
                m.is_default = i == model_index;
            }
            droidgear_core::hermes::save_hermes_profile_for_home(&app.home_dir, profile.clone())
                .map_err(anyhow::Error::msg)?;
            app.hermes_detail = Some(profile);
            app.set_toast("Imported from channel", false);
            Ok(())
        }
        app::InputAction::PiCreateProfile => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }

            let before = droidgear_core::pi::list_pi_profiles_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let before_ids = before
                .iter()
                .map(|p| p.id.clone())
                .collect::<std::collections::HashSet<String>>();

            let profile = droidgear_core::pi::PiProfile {
                id: String::new(),
                name: trimmed.to_string(),
                description: None,
                created_at: String::new(),
                updated_at: String::new(),
                providers: std::collections::HashMap::new(),
            };
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;

            refresh_pi(app);
            if let Some((idx, p)) = app
                .pi_profiles
                .iter()
                .enumerate()
                .find(|(_, p)| !before_ids.contains(&p.id))
            {
                app.pi_index = idx;
                app.pi_detail_id = Some(p.id.clone());
                app.pi_detail_field_index = 0;
                app.pi_provider_index = 0;
                app.pi_provider_field_index = 0;
                app.pi_model_index = 0;
                app.pi_model_field_index = 0;
                app.screen = app::Screen::PiProfile;
                refresh_pi_detail(app);
            }

            Ok(())
        }
        app::InputAction::PiDuplicate { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            let new_profile =
                droidgear_core::pi::duplicate_pi_profile_for_home(&app.home_dir, &id, trimmed)
                    .map_err(anyhow::Error::msg)?;
            refresh_pi(app);
            if let Some(idx) = app.pi_profiles.iter().position(|p| p.id == new_profile.id) {
                app.pi_index = idx;
            }
            Ok(())
        }
        app::InputAction::PiSetProfileName { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            let mut profile = droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            profile.name = trimmed.to_string();
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetProfileDescription { id } => {
            let mut profile = droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            profile.description = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiAddProvider { profile_id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Provider id is required"));
            }
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            if profile.providers.contains_key(trimmed) {
                return Err(anyhow::Error::msg("Provider already exists"));
            }
            profile.providers.insert(
                trimmed.to_string(),
                droidgear_core::pi::PiProviderConfig::default(),
            );
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;

            app.pi_provider_index = 0;
            app.pi_provider_field_index = 0;
            app.pi_model_index = 0;
            app.pi_model_field_index = 0;
            refresh_pi_detail(app);
            Ok(())
        }
        app::InputAction::PiAddProviderFromChannel { profile_id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Provider id is required"));
            }
            // Create the empty provider
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            if profile.providers.contains_key(trimmed) {
                return Err(anyhow::Error::msg("Provider already exists"));
            }
            let provider_id = trimmed.to_string();
            profile.providers.insert(
                provider_id.clone(),
                droidgear_core::pi::PiProviderConfig::default(),
            );
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            refresh_pi_detail(app);

            // Refresh channels and show selection
            refresh_channels(app);
            let enabled_channels: Vec<String> = app
                .channels
                .iter()
                .filter(|c| c.enabled)
                .map(|c| format!("{} ({})", c.name, c.base_url))
                .collect();
            if enabled_channels.is_empty() {
                return Err(anyhow::anyhow!(
                    "No enabled channels found. Add a channel first."
                ));
            }
            app.modal = Some(app::Modal::Select {
                title: "Select channel to import from".to_string(),
                options: enabled_channels,
                index: 0,
                action: app::SelectAction::PiAddProviderFromChannel {
                    profile_id,
                    provider_id,
                },
            });
            Ok(())
        }
        app::InputAction::PiSetProviderBaseUrl {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.base_url = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetProviderApiKey {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.api_key = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiAddModel {
            profile_id,
            provider_id,
        } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Model id is required"));
            }
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let new_index = provider.models.len();
            let mut model = droidgear_core::pi::PiModel {
                id: trimmed.to_string(),
                ..Default::default()
            };
            droidgear_core::pi::enrich_pi_model_from_registry(&mut model);
            provider.models.push(model);
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.pi_model_index = new_index;
            app.pi_model_field_index = 0;
            app.screen = app::Screen::PiModel;
            refresh_pi_detail(app);
            Ok(())
        }
        app::InputAction::PiSetModelId {
            profile_id,
            provider_id,
            model_index,
        } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Model id is required"));
            }
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.id = trimmed.to_string();
            droidgear_core::pi::enrich_pi_model_from_registry(model);
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetModelName {
            profile_id,
            provider_id,
            model_index,
        } => {
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.name = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetModelType {
            profile_id,
            provider_id,
            model_index,
        } => {
            pi_update_model(
                &app.home_dir,
                &profile_id,
                &provider_id,
                model_index,
                |model| {
                    model.model_type = (!trimmed.is_empty()).then(|| trimmed.to_string());
                },
            )?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetModelApi {
            profile_id,
            provider_id,
            model_index,
        } => {
            pi_update_model(
                &app.home_dir,
                &profile_id,
                &provider_id,
                model_index,
                |model| {
                    model.api = (!trimmed.is_empty()).then(|| trimmed.to_string());
                },
            )?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetModelBaseUrl {
            profile_id,
            provider_id,
            model_index,
        } => {
            pi_update_model(
                &app.home_dir,
                &profile_id,
                &provider_id,
                model_index,
                |model| {
                    model.base_url = (!trimmed.is_empty()).then(|| trimmed.to_string());
                },
            )?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetModelInputLimits {
            profile_id,
            provider_id,
            model_index,
        } => {
            let value = parse_optional_json(trimmed)?;
            pi_update_model(
                &app.home_dir,
                &profile_id,
                &provider_id,
                model_index,
                |model| {
                    model.input_limits = value.clone();
                },
            )?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetModelPromptCache {
            profile_id,
            provider_id,
            model_index,
        } => {
            let value = parse_optional_json(trimmed)?;
            pi_update_model(
                &app.home_dir,
                &profile_id,
                &provider_id,
                model_index,
                |model| {
                    model.prompt_cache = value.clone();
                },
            )?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetModelSamplingParams {
            profile_id,
            provider_id,
            model_index,
        } => {
            // One JSON object covers both `samplingParams` and
            // `samplingParamsByThinkingLevel`, keyed by their config names.
            let parsed = parse_optional_json(trimmed)?;
            let (params, by_level) = sampling_params_from_json(parsed)?;
            pi_update_model(
                &app.home_dir,
                &profile_id,
                &provider_id,
                model_index,
                |model| {
                    model.sampling_params = (!params.is_empty()).then(|| params.clone());
                    model.sampling_params_by_thinking_level =
                        (!by_level.is_empty()).then(|| by_level.clone());
                },
            )?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetProviderName {
            profile_id,
            provider_id,
        } => {
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.name = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetDefaultProvider => {
            let mut settings = pi_settings_draft(app)?;
            settings.default_provider = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::pi::save_pi_settings_for_home(&app.home_dir, &settings)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Default provider saved", false);
            Ok(())
        }
        app::InputAction::PiSetDefaultModel => {
            let mut settings = pi_settings_draft(app)?;
            settings.default_model = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::pi::save_pi_settings_for_home(&app.home_dir, &settings)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Default model saved", false);
            Ok(())
        }
        app::InputAction::PiSetDefaultThinkingLevel => {
            let mut settings = pi_settings_draft(app)?;
            settings.default_thinking_level = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::pi::save_pi_settings_for_home(&app.home_dir, &settings)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Default thinking level saved", false);
            Ok(())
        }
        app::InputAction::PiSaveSubscriptionApiKey { provider_id } => {
            droidgear_core::pi_subscriptions::save_pi_subscription_api_key_for_home(
                &app.home_dir,
                &provider_id,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_pi_subscriptions(app);
            app.set_toast(format!("Saved plan API key for {provider_id}"), false);
            Ok(())
        }
        app::InputAction::PiSetModelContextWindow {
            profile_id,
            provider_id,
            model_index,
        } => {
            let context_window = trimmed
                .parse::<u32>()
                .map_err(|_| anyhow::Error::msg("Invalid context window"))?;
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.context_window = context_window;
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetModelMaxTokens {
            profile_id,
            provider_id,
            model_index,
        } => {
            let max_tokens = trimmed
                .parse::<u32>()
                .map_err(|_| anyhow::Error::msg("Invalid max tokens"))?;
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.max_tokens = max_tokens;
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::PiSetModelCost {
            profile_id,
            provider_id,
            model_index,
        } => {
            // Parse comma-separated: input,output,cacheRead,cacheWrite
            let parts: Vec<&str> = trimmed.split(',').map(|s| s.trim()).collect();
            if parts.len() != 4 {
                return Err(anyhow::Error::msg(
                    "Expected 4 comma-separated values: input,output,cacheRead,cacheWrite",
                ));
            }
            let input = parts[0]
                .parse::<f64>()
                .map_err(|_| anyhow::Error::msg("Invalid cost input value"))?;
            let output = parts[1]
                .parse::<f64>()
                .map_err(|_| anyhow::Error::msg("Invalid cost output value"))?;
            let cache_read = parts[2]
                .parse::<f64>()
                .map_err(|_| anyhow::Error::msg("Invalid cost cacheRead value"))?;
            let cache_write = parts[3]
                .parse::<f64>()
                .map_err(|_| anyhow::Error::msg("Invalid cost cacheWrite value"))?;
            let mut profile =
                droidgear_core::pi::get_pi_profile_for_home(&app.home_dir, &profile_id)
                    .map_err(anyhow::Error::msg)?;
            let Some(provider) = profile.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.cost = Some(droidgear_core::pi::PiModelCost {
                input,
                output,
                cache_read,
                cache_write,
                tiers: None,
                extra: Default::default(),
            });
            droidgear_core::pi::save_pi_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::DshAddProvider => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Provider id is required"));
            }
            let config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            if config.providers.contains_key(trimmed) {
                return Err(anyhow::Error::msg("Provider already exists"));
            }
            let provider_id = trimmed.to_string();
            super::keys_dsh::dsh_save_provider(
                app,
                &provider_id,
                &super::keys_dsh::dsh_default_provider_config(),
            )?;

            refresh_dsh(app);
            if let Some(idx) = app
                .dsh_providers
                .iter()
                .position(|(id, _)| id == &provider_id)
            {
                app.dsh_index = idx;
                app.dsh_provider_id = Some(provider_id);
                app.dsh_provider_field_index = 0;
                app.dsh_model_index = 0;
                app.dsh_model_field_index = 0;
                app.screen = app::Screen::DshProvider;
            }
            Ok(())
        }
        app::InputAction::DshAddProviderFromChannel => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Provider id is required"));
            }
            let config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            if config.providers.contains_key(trimmed) {
                return Err(anyhow::Error::msg("Provider already exists"));
            }
            let provider_id = trimmed.to_string();
            super::keys_dsh::dsh_save_provider(
                app,
                &provider_id,
                &super::keys_dsh::dsh_default_provider_config(),
            )?;
            refresh_dsh(app);

            refresh_channels(app);
            let enabled_channels: Vec<String> = app
                .channels
                .iter()
                .filter(|c| c.enabled)
                .map(|c| format!("{} ({})", c.name, c.base_url))
                .collect();
            if enabled_channels.is_empty() {
                return Err(anyhow::anyhow!(
                    "No enabled channels found. Add a channel first."
                ));
            }
            app.dsh_import_pending_provider_id = Some(provider_id);
            app.modal = Some(app::Modal::Select {
                title: "Select channel to import from".to_string(),
                options: enabled_channels,
                index: 0,
                action: app::SelectAction::DshImportFromChannel {
                    provider_id: app.dsh_import_pending_provider_id.clone().unwrap(),
                },
            });
            Ok(())
        }
        app::InputAction::DshImportSetApiKey { provider_id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("API key is required"));
            }
            app.dsh_import_pending_api_key = Some(trimmed.to_string());
            let base_url = app.dsh_import_pending_base_url.clone().unwrap_or_default();
            let models =
                droidgear_core::channel::fetch_models_by_api_key_blocking(&base_url, trimmed, None)
                    .map_err(|e| anyhow::anyhow!("{e}"))?;
            app.dsh_import_pending_models = Some(models.clone());
            let selected_bools: Vec<bool> = vec![true; models.len()];
            app.pending_multi_selected = Some(selected_bools.clone());
            let options: Vec<String> = models.iter().map(|m| m.id.clone()).collect();
            app.modal = Some(app::Modal::MultiSelect {
                title: "Select models to import (Tab/c: confirm)".to_string(),
                options,
                selected: selected_bools,
                index: 0,
                action: app::SelectAction::DshImportToggleModel { provider_id },
            });
            Ok(())
        }
        app::InputAction::DshSetProviderDisplayName { provider_id } => {
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.display_name = (!trimmed.is_empty()).then(|| trimmed.to_string());
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::DshSetProviderBaseUrl { provider_id } => {
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.base_url = (!trimmed.is_empty()).then(|| trimmed.to_string());
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::DshSetProviderApiKeyEnv { provider_id } => {
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.api_key_env = (!trimmed.is_empty()).then(|| trimmed.to_string());
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::DshSetProviderApiKey { provider_id } => {
            let config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(env_name) = provider
                .api_key_env
                .clone()
                .filter(|v| !v.trim().is_empty())
            else {
                return Err(anyhow::Error::msg(
                    "API key env var not set; set it first, then the key value",
                ));
            };
            droidgear_core::dsh::save_dsh_credential_ref_for_home(
                &app.home_dir,
                &env_name,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::DshSetProviderReasoning { provider_id } => {
            if let Some(message) = super::keys_dsh::dsh_provider_reasoning_error(trimmed) {
                return Err(anyhow::Error::msg(message));
            }
            let normalized = trimmed.to_ascii_lowercase();
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            provider.reasoning = if normalized.is_empty() {
                None
            } else {
                Some(normalized)
            };
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            app.set_toast("Saved", false);
            refresh_dsh(app);
            Ok(())
        }
        app::InputAction::DshSetOfficialApiKey => {
            // Resolve the ref at submit time so a config edit made since the
            // dialog opened is respected.
            let env_name = resolve_dsh_official_api_key_env(app);
            droidgear_core::dsh::save_dsh_credential_ref_for_home(
                &app.home_dir,
                &env_name,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            match droidgear_core::dsh::read_dsh_credentials_for_home(&app.home_dir) {
                Ok(credentials) => app.dsh_credentials = credentials.refs,
                Err(error) => app.set_toast(error, true),
            }
            app.dsh_official_api_key_env = env_name.clone();
            app.dsh_official_api_key_configured = !trimmed.is_empty();
            if trimmed.is_empty() {
                app.set_toast(format!("Cleared {env_name}"), false);
            } else {
                app.set_toast(format!("Saved {env_name}"), false);
            }
            Ok(())
        }
        app::InputAction::DshAddModel { provider_id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Model id is required"));
            }
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let new_index = provider.models.len();
            provider.models.push(droidgear_core::dsh::DshModel {
                id: trimmed.to_string(),
                ..Default::default()
            });
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            app.dsh_model_index = new_index;
            app.dsh_model_field_index = 0;
            app.screen = app::Screen::DshModel;
            refresh_dsh(app);
            Ok(())
        }
        app::InputAction::DshSetModelId {
            provider_id,
            model_index,
        } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Model id is required"));
            }
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.id = trimmed.to_string();
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::DshSetModelName {
            provider_id,
            model_index,
        } => {
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.name = (!trimmed.is_empty()).then(|| trimmed.to_string());
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::DshSetModelContextWindow {
            provider_id,
            model_index,
        } => {
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.context_window = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid context window"))?,
                )
            };
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::DshSetModelMaxTokens {
            provider_id,
            model_index,
        } => {
            let mut config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get_mut(&provider_id) else {
                return Err(anyhow::Error::msg("Provider not found"));
            };
            let Some(model) = provider.models.get_mut(model_index) else {
                return Err(anyhow::Error::msg("Model not found"));
            };
            model.max_tokens = if trimmed.is_empty() {
                None
            } else {
                Some(
                    trimmed
                        .parse::<u32>()
                        .map_err(|_| anyhow::Error::msg("Invalid max tokens"))?,
                )
            };
            super::keys_dsh::dsh_save_provider(app, &provider_id, provider)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::DshConfigSetField {
            entry_id,
            field_name,
            kind,
        } => {
            super::keys_dsh_config::dsh_config_save_field_value(
                app,
                &entry_id,
                &field_name,
                &kind,
                trimmed,
            )?;
            Ok(())
        }
        app::InputAction::OmpCreateProfile => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }

            let before = droidgear_core::omp::list_omp_profiles_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let before_ids = before
                .iter()
                .map(|p| p.id.clone())
                .collect::<std::collections::HashSet<String>>();

            let profile = droidgear_core::omp::OmpProfile {
                id: String::new(),
                name: trimmed.to_string(),
                description: None,
                created_at: String::new(),
                updated_at: String::new(),
                model_roles: droidgear_core::omp::OmpModelRoles::default(),
                default_thinking_level: None,
                model_presets: None,
            };
            droidgear_core::omp::save_omp_profile_for_home(&app.home_dir, profile)
                .map_err(anyhow::Error::msg)?;

            refresh_omp(app);
            if let Some((idx, p)) = app
                .omp_profiles
                .iter()
                .enumerate()
                .find(|(_, p)| !before_ids.contains(&p.id))
            {
                app.omp_index = idx;
                app.omp_detail_id = Some(p.id.clone());
                app.omp_detail_field_index = 0;
                app.screen = app::Screen::OmpProfile;
                refresh_omp_detail(app);
            }

            Ok(())
        }
        app::InputAction::OmpDuplicate { id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            let new_profile =
                droidgear_core::omp::duplicate_omp_profile_for_home(&app.home_dir, &id, trimmed)
                    .map_err(anyhow::Error::msg)?;
            refresh_omp(app);
            if let Some(idx) = app.omp_profiles.iter().position(|p| p.id == new_profile.id) {
                app.omp_index = idx;
            }
            Ok(())
        }
        app::InputAction::OmpUpdateProfileName => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile name is required"));
            }
            if let Some(ref mut profile) = app.omp_detail {
                profile.name = trimmed.to_string();
            }
            app.set_toast("Saved (in-memory)", false);
            Ok(())
        }
        app::InputAction::OmpUpdateProfileDescription => {
            if let Some(ref mut profile) = app.omp_detail {
                profile.description = (!trimmed.is_empty()).then(|| trimmed.to_string());
            }
            app.set_toast("Saved (in-memory)", false);
            Ok(())
        }
        app::InputAction::OmpUpdateModelRole { role } => {
            if !droidgear_core::omp_roles::OMP_ROLE_NAMES.contains(&role.as_str()) {
                return Err(anyhow::Error::msg(format!("Unknown model role: {role}")));
            }
            if let Some(ref mut profile) = app.omp_detail {
                droidgear_core::omp_roles::set_role_value(
                    &mut profile.model_roles,
                    &role,
                    (!trimmed.is_empty()).then(|| trimmed.to_string()),
                );
            }
            app.set_toast("Saved (in-memory)", false);
            Ok(())
        }
        app::InputAction::OmpUpdateDefaultThinkingLevel => {
            if let Some(ref mut profile) = app.omp_detail {
                profile.default_thinking_level = (!trimmed.is_empty()).then(|| trimmed.to_string());
            }
            app.set_toast("Saved (in-memory)", false);
            Ok(())
        }
        app::InputAction::OmpUpdateModelPresets => {
            if trimmed.is_empty() {
                if let Some(ref mut profile) = app.omp_detail {
                    profile.model_presets = None;
                }
                app.set_toast("Model presets cleared (in-memory)", false);
                return Ok(());
            }
            let parsed: std::collections::HashMap<String, serde_json::Value> =
                serde_json::from_str(trimmed)
                    .map_err(|e| anyhow::Error::msg(format!("Invalid model presets JSON: {e}")))?;
            if let Some(ref mut profile) = app.omp_detail {
                profile.model_presets = Some(parsed);
            }
            app.set_toast("Saved (in-memory)", false);
            Ok(())
        }
        app::InputAction::OmpSetCustomProviderModels { provider_id } => {
            let models: Vec<droidgear_core::omp::OmpCustomModel> = serde_json::from_str(trimmed)
                .map_err(|e| anyhow::Error::msg(format!("Invalid models JSON: {e}")))?;
            omp_update_provider(&app.home_dir, &provider_id, |provider| {
                provider.models = models.clone();
            })?;
            refresh_omp_custom_providers(app);
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OmpSetCustomProviderTransport { provider_id } => {
            omp_update_provider(&app.home_dir, &provider_id, |provider| {
                provider.transport = (!trimmed.is_empty()).then(|| trimmed.to_string());
            })?;
            refresh_omp_custom_providers(app);
            app.set_toast("Saved", false);
            Ok(())
        }
        app::InputAction::OmpCreateCustomProvider => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Provider ID is required"));
            }
            let existing = droidgear_core::omp::read_omp_custom_providers_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            if existing.providers.iter().any(|p| p.provider_id == trimmed) {
                return Err(anyhow::Error::msg("Provider already exists"));
            }
            droidgear_core::omp::save_omp_custom_provider_for_home(
                &app.home_dir,
                trimmed,
                droidgear_core::omp::OmpCustomProvider::default(),
            )
            .map_err(anyhow::Error::msg)?;
            refresh_omp_custom_providers(app);
            app.omp_provider_id = Some(trimmed.to_string());
            app.omp_provider_index = app
                .omp_custom_providers
                .iter()
                .position(|p| p.provider_id == trimmed)
                .unwrap_or(0);
            app.omp_provider_field_index = 0;
            app.screen = app::Screen::OmpProvider;
            Ok(())
        }
        app::InputAction::OmpSetCustomProviderBaseUrl { provider_id } => {
            let current = droidgear_core::omp::read_omp_custom_providers_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let mut provider = current
                .providers
                .into_iter()
                .find(|p| p.provider_id == provider_id)
                .map(|p| p.config)
                .ok_or_else(|| anyhow::anyhow!("Provider not found"))?;
            provider.base_url = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::omp::save_omp_custom_provider_for_home(
                &app.home_dir,
                &provider_id,
                provider,
            )
            .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::InputAction::OmpSetCustomProviderApi { provider_id } => {
            let current = droidgear_core::omp::read_omp_custom_providers_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let mut provider = current
                .providers
                .into_iter()
                .find(|p| p.provider_id == provider_id)
                .map(|p| p.config)
                .ok_or_else(|| anyhow::anyhow!("Provider not found"))?;
            provider.api = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::omp::save_omp_custom_provider_for_home(
                &app.home_dir,
                &provider_id,
                provider,
            )
            .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::InputAction::OmpSetCustomProviderApiKey { provider_id } => {
            let current = droidgear_core::omp::read_omp_custom_providers_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let mut provider = current
                .providers
                .into_iter()
                .find(|p| p.provider_id == provider_id)
                .map(|p| p.config)
                .ok_or_else(|| anyhow::anyhow!("Provider not found"))?;
            provider.api_key = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::omp::save_omp_custom_provider_for_home(
                &app.home_dir,
                &provider_id,
                provider,
            )
            .map_err(anyhow::Error::msg)?;
            Ok(())
        }
        app::InputAction::OmpImportCustomProviderApiKey { provider_id } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("API key is required"));
            }
            omp_open_model_selection(app, provider_id, trimmed.to_string())
        }
        app::InputAction::FactoryAuthSaveProfile => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile ID is required"));
            }
            droidgear_core::factory_auth_profiles::save_current_as_profile_for_home(
                &app.home_dir,
                trimmed,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast(format!("Saved as '{trimmed}'"), false);
            Ok(())
        }
        app::InputAction::FactoryAuthRename { name } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Label is required"));
            }
            droidgear_core::factory_auth_profiles::rename_profile_for_home(
                &app.home_dir,
                &name,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Renamed", false);
            Ok(())
        }
        app::InputAction::DroidSettingsLink => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Path is required"));
            }
            let path = if let Some(rest) = trimmed.strip_prefix("~/") {
                app.home_dir.join(rest).to_string_lossy().to_string()
            } else {
                trimmed.to_string()
            };
            let info = droidgear_core::droid_settings_files::link_settings_file_for_home(
                &app.home_dir,
                &path,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_droid_settings_files(app);
            app.set_toast(
                format!(
                    "Linked '{}' and set it as the active settings file",
                    info.name
                ),
                false,
            );
            Ok(())
        }
        app::InputAction::CodexAuthSaveProfile => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Profile ID is required"));
            }
            droidgear_core::codex_auth_profiles::save_current_as_profile_for_home(
                &app.home_dir,
                trimmed,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast(format!("Saved as '{trimmed}'"), false);
            Ok(())
        }
        app::InputAction::CodexAuthRename { name } => {
            if trimmed.is_empty() {
                return Err(anyhow::Error::msg("Label is required"));
            }
            droidgear_core::codex_auth_profiles::rename_profile_for_home(
                &app.home_dir,
                &name,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast("Renamed", false);
            Ok(())
        }
        app::InputAction::MinimaxCreateProvider => {
            let key = trimmed.to_string();
            droidgear_core::minimax::validate_minimax_provider_id(&key)
                .map_err(anyhow::Error::msg)?;
            if app.minimax_provider_ids.contains(&key) {
                return Err(anyhow::anyhow!("Provider '{key}' already exists"));
            }
            app.minimax_provider_id = Some(key);
            app.minimax_provider_draft = Some(super::keys_minimax::new_minimax_provider());
            app.minimax_provider_field_index = 0;
            app.minimax_model_index = 0;
            app.minimax_model_id = None;
            app.screen = app::Screen::MinimaxProvider;
            Ok(())
        }
        app::InputAction::MinimaxDuplicateProvider { provider_id } => {
            let key = trimmed.to_string();
            droidgear_core::minimax::validate_minimax_provider_id(&key)
                .map_err(anyhow::Error::msg)?;
            if app.minimax_provider_ids.contains(&key) {
                return Err(anyhow::anyhow!("Provider '{key}' already exists"));
            }
            let source = app
                .minimax_config
                .as_ref()
                .and_then(|config| config.providers.get(&provider_id))
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("Provider '{provider_id}' not found"))?;
            let mut copy = source.clone();
            if let Some(name) = copy.name.as_mut() {
                name.push_str(" (copy)");
            }
            droidgear_core::minimax::save_minimax_provider_for_home(&app.home_dir, &key, &copy)
                .map_err(anyhow::Error::msg)?;
            refresh_minimax(app);
            if let Some(index) = app.minimax_provider_ids.iter().position(|id| *id == key) {
                app.minimax_provider_index = index;
            }
            app.set_toast(format!("Duplicated as '{key}'"), false);
            Ok(())
        }
        app::InputAction::MinimaxSetProviderName => {
            update_minimax_draft_current(app, |provider| {
                provider.name = Some(trimmed.to_string());
            })?;
            Ok(())
        }
        app::InputAction::MinimaxSetProviderKind => {
            update_minimax_draft_current(app, |provider| {
                provider.kind = Some(trimmed.to_string());
            })?;
            Ok(())
        }
        app::InputAction::MinimaxSetProviderBaseUrl => {
            update_minimax_draft_current(app, |provider| {
                let mut options = provider.options.clone().unwrap_or_default();
                options.base_url = Some(trimmed.to_string());
                provider.options = Some(options);
            })?;
            Ok(())
        }
        app::InputAction::MinimaxSetProviderApiKey => {
            update_minimax_draft_current(app, |provider| {
                let mut options = provider.options.clone().unwrap_or_default();
                options.api_key = Some(trimmed.to_string());
                provider.options = Some(options);
            })?;
            Ok(())
        }
        app::InputAction::MinimaxAddModel { provider_id } => {
            let model_id = trimmed.to_string();
            update_minimax_draft(app, &provider_id, |provider| {
                provider
                    .models
                    .entry(model_id.clone())
                    .or_insert_with(super::keys_minimax::new_minimax_model);
            })?;
            app.minimax_model_id = Some(model_id);
            app.minimax_model_field_index = 0;
            app.screen = app::Screen::MinimaxModel;
            Ok(())
        }
        app::InputAction::MinimaxSetModelId {
            provider_id,
            model_id,
        } => {
            let new_id = trimmed.to_string();
            update_minimax_draft(app, &provider_id, |provider| {
                if let Some(model) = provider.models.remove(&model_id) {
                    provider.models.insert(new_id.clone(), model);
                }
            })?;
            app.minimax_model_id = Some(new_id);
            Ok(())
        }
        app::InputAction::MinimaxSetModelName {
            provider_id,
            model_id,
        } => {
            let name = trimmed.to_string();
            update_minimax_model(app, &provider_id, &model_id, |model| {
                model.name = Some(name);
            })?;
            Ok(())
        }
        app::InputAction::MinimaxSetModelContextLimit {
            provider_id,
            model_id,
        } => {
            let context = parse_minimax_token_count(trimmed)?;
            update_minimax_model(app, &provider_id, &model_id, |model| {
                let mut limit = model.limit.clone().unwrap_or_default();
                limit.context = context;
                model.limit = Some(limit);
            })?;
            Ok(())
        }
        app::InputAction::MinimaxSetModelOutputLimit {
            provider_id,
            model_id,
        } => {
            let output = parse_minimax_token_count(trimmed)?;
            update_minimax_model(app, &provider_id, &model_id, |model| {
                let mut limit = model.limit.clone().unwrap_or_default();
                limit.output = output;
                model.limit = Some(limit);
            })?;
            Ok(())
        }
        app::InputAction::MinimaxSetModelModalities {
            provider_id,
            model_id,
        } => {
            let modalities: droidgear_core::minimax::MinimaxModalities =
                serde_json::from_str(trimmed)
                    .map_err(|e| anyhow::Error::msg(format!("Invalid modalities JSON: {e}")))?;
            update_minimax_model(app, &provider_id, &model_id, |model| {
                model.modalities = Some(modalities);
            })?;
            Ok(())
        }
        app::InputAction::MinimaxSetModelEffortOptions {
            provider_id,
            model_id,
        } => {
            let options: Vec<String> = trimmed
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
                .collect();
            update_minimax_model(app, &provider_id, &model_id, |model| {
                let mut thinking = model.thinking.clone().unwrap_or_default();
                thinking.effort_options = options;
                model.thinking = Some(thinking);
            })?;
            Ok(())
        }
        app::InputAction::MinimaxSetRuntimeDefaultModelVariant => {
            let value = (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::minimax::set_minimax_runtime_value_for_home(
                &app.home_dir,
                "defaultModelVariant",
                value.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            refresh_minimax(app);
            app.set_toast("defaultModelVariant updated", false);
            Ok(())
        }
        app::InputAction::MinimaxImportProviderApiKey { provider_id } => {
            super::minimax_import::open_minimax_model_selection(
                app,
                provider_id,
                trimmed.to_string(),
            )?;
            Ok(())
        }
        app::InputAction::AntigravitySetCliField { field } => {
            let mut cfg =
                droidgear_core::antigravity::read_antigravity_config_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;
            let next = (!trimmed.is_empty()).then(|| trimmed.to_string());
            match field.as_str() {
                "model" => cfg.cli.model = next,
                "orchestratorPlanner" => cfg.cli.orchestrator_planner = next,
                "orchestratorExecutor" => cfg.cli.orchestrator_executor = next,
                _ => {}
            }
            droidgear_core::antigravity::save_antigravity_cli_settings_for_home(
                &app.home_dir,
                &cfg.cli,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_antigravity_config(app);
            app.set_toast(format!("Updated {field}"), false);
            Ok(())
        }
        app::InputAction::AntigravitySetDesktopRemoteHost => {
            let mut cfg =
                droidgear_core::antigravity::read_antigravity_config_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;
            cfg.desktop.remote_control_hostname =
                (!trimmed.is_empty()).then(|| trimmed.to_string());
            droidgear_core::antigravity::save_antigravity_desktop_settings_for_home(
                &app.home_dir,
                &cfg.desktop,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_antigravity_config(app);
            app.set_toast("Updated Remote Control hostname", false);
            Ok(())
        }
        app::InputAction::AntigravityAddWorkspace => {
            droidgear_core::antigravity::add_antigravity_trusted_workspace_for_home(
                &app.home_dir,
                trimmed,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_antigravity_config(app);
            app.set_toast("Added trusted workspace", false);
            Ok(())
        }
        app::InputAction::AntigravityAddPermission { bucket } => {
            if trimmed.is_empty() {
                anyhow::bail!("Permission rule cannot be empty");
            }
            let mut cfg =
                droidgear_core::antigravity::read_antigravity_config_for_home(&app.home_dir)
                    .map_err(anyhow::Error::msg)?;
            let target = match bucket.as_str() {
                "allow" => &mut cfg.cli.permissions.allow,
                "ask" => &mut cfg.cli.permissions.ask,
                "deny" => &mut cfg.cli.permissions.deny,
                other => anyhow::bail!("Unknown permission bucket: {other}"),
            };
            if !target.iter().any(|existing| existing == trimmed) {
                target.push(trimmed.to_string());
            }
            droidgear_core::antigravity::save_antigravity_cli_settings_for_home(
                &app.home_dir,
                &cfg.cli,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_antigravity_config(app);
            app.set_toast(format!("Added [{bucket}] rule"), false);
            Ok(())
        }
        app::InputAction::AntigravityAddMcpStdio => {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() < 2 {
                anyhow::bail!("Expected: <name> <command> [args...]");
            }
            let server = droidgear_core::antigravity_mcp::AntigravityMcpServer {
                name: parts[0].to_string(),
                config: droidgear_core::antigravity_mcp::AntigravityMcpServerConfig {
                    transport: droidgear_core::antigravity_mcp::AntigravityMcpTransport::Stdio,
                    disabled: false,
                    command: Some(parts[1].to_string()),
                    args: (parts.len() > 2)
                        .then(|| parts[2..].iter().map(|s| (*s).to_string()).collect()),
                    env: None,
                    cwd: None,
                    url: None,
                    headers: None,
                    timeout_seconds: None,
                },
            };
            droidgear_core::antigravity_mcp::save_antigravity_mcp_server_for_home(
                &app.home_dir,
                server,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_antigravity_mcp(app);
            app.set_toast(format!("Saved MCP server '{}'", parts[0]), false);
            Ok(())
        }
        app::InputAction::AntigravityAddMcpHttp => {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() != 2 {
                anyhow::bail!("Expected: <name> <https://...>");
            }
            let server = droidgear_core::antigravity_mcp::AntigravityMcpServer {
                name: parts[0].to_string(),
                config: droidgear_core::antigravity_mcp::AntigravityMcpServerConfig {
                    transport: droidgear_core::antigravity_mcp::AntigravityMcpTransport::Http,
                    disabled: false,
                    command: None,
                    args: None,
                    env: None,
                    cwd: None,
                    url: Some(parts[1].to_string()),
                    headers: None,
                    timeout_seconds: None,
                },
            };
            droidgear_core::antigravity_mcp::save_antigravity_mcp_server_for_home(
                &app.home_dir,
                server,
            )
            .map_err(anyhow::Error::msg)?;
            refresh_antigravity_mcp(app);
            app.set_toast(format!("Saved MCP server '{}'", parts[0]), false);
            Ok(())
        }
        app::InputAction::SessionExportSetKeyword => {
            if let Some(ref mut state) = app.session_export {
                state.keyword = trimmed.to_string();
                state.cursor = 0;
            }
            Ok(())
        }
        app::InputAction::SessionExportSelectRecentTurns => {
            let n: usize = trimmed
                .parse()
                .map_err(|_| anyhow::anyhow!("Expected a positive number of turns"))?;
            if n == 0 {
                anyhow::bail!("Turn count must be >= 1");
            }
            if let Some(ref mut state) = app.session_export {
                keys_session_export::apply_recent_turns(state, n);
            }
            Ok(())
        }
        app::InputAction::SessionExportSelectRecentMessages => {
            let n: usize = trimmed
                .parse()
                .map_err(|_| anyhow::anyhow!("Expected a positive number of messages"))?;
            if n == 0 {
                anyhow::bail!("Message count must be >= 1");
            }
            if let Some(ref mut state) = app.session_export {
                keys_session_export::apply_recent_messages(state, n);
            }
            Ok(())
        }
        app::InputAction::SessionExportWriteFile => {
            keys_session_export::execute_single_export_write(app, trimmed)
        }
        app::InputAction::SessionBatchExportSetKeyword => {
            if let Some(ref mut state) = app.session_batch_export {
                state.keyword = trimmed.to_string();
                state.cursor = 0;
            }
            Ok(())
        }
        app::InputAction::SessionBatchExportSelectRecentSessions => {
            let n: usize = trimmed
                .parse()
                .map_err(|_| anyhow::anyhow!("Expected a positive session count"))?;
            if n == 0 {
                anyhow::bail!("Session count must be >= 1");
            }
            if let Some(ref mut state) = app.session_batch_export {
                keys_session_export::select_recent_batch_sessions(state, n);
            }
            Ok(())
        }
        app::InputAction::SessionBatchExportSetRecentTurns => {
            if trimmed.is_empty() || trimmed == "0" {
                if let Some(ref mut state) = app.session_batch_export {
                    state.recent_turns = None;
                }
                return Ok(());
            }
            let n: u32 = trimmed.parse().map_err(|_| {
                anyhow::anyhow!("Expected a positive turn count (or empty for all)")
            })?;
            if let Some(ref mut state) = app.session_batch_export {
                state.recent_turns = Some(n);
            }
            Ok(())
        }
        app::InputAction::SessionBatchExportWriteDir => {
            keys_session_export::execute_batch_export_write(app, trimmed)
        }
    }
}

/// Apply a change to the open MiniMax provider draft.
fn update_minimax_draft<F>(
    app: &mut app::App,
    provider_id: &str,
    mutate: F,
) -> Result<(), anyhow::Error>
where
    F: FnOnce(&mut droidgear_core::minimax::MinimaxProvider),
{
    if app.minimax_provider_id.as_deref() != Some(provider_id) {
        return Err(anyhow::anyhow!(
            "MiniMax provider '{provider_id}' is no longer open"
        ));
    }
    let Some(draft) = app.minimax_provider_draft.as_mut() else {
        return Err(anyhow::anyhow!("No MiniMax provider loaded"));
    };
    mutate(draft);
    Ok(())
}

/// Apply a change to the open MiniMax provider draft without an id guard.
fn update_minimax_draft_current<F>(app: &mut app::App, mutate: F) -> Result<(), anyhow::Error>
where
    F: FnOnce(&mut droidgear_core::minimax::MinimaxProvider),
{
    let Some(draft) = app.minimax_provider_draft.as_mut() else {
        return Err(anyhow::anyhow!("No MiniMax provider loaded"));
    };
    mutate(draft);
    Ok(())
}

/// Apply a change to one model of the open MiniMax provider draft.
fn update_minimax_model<F>(
    app: &mut app::App,
    provider_id: &str,
    model_id: &str,
    mutate: F,
) -> Result<(), anyhow::Error>
where
    F: FnOnce(&mut droidgear_core::minimax::MinimaxModel),
{
    if app.minimax_provider_id.as_deref() != Some(provider_id) {
        return Err(anyhow::anyhow!(
            "MiniMax provider '{provider_id}' is no longer open"
        ));
    }
    let Some(draft) = app.minimax_provider_draft.as_mut() else {
        return Err(anyhow::anyhow!("No MiniMax provider loaded"));
    };
    let Some(model) = draft.models.get_mut(model_id) else {
        return Err(anyhow::anyhow!("Model '{model_id}' not found"));
    };
    mutate(model);
    Ok(())
}

/// Parse a token limit: an empty value clears it, a number sets it.
fn parse_minimax_token_count(value: &str) -> Result<Option<u64>, anyhow::Error> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    trimmed
        .parse::<u64>()
        .map(Some)
        .map_err(|_| anyhow::anyhow!("'{value}' is not a token count"))
}

/// Load/modify/save one Pi model through the profile file (the TUI never writes
/// models.json directly).
fn pi_update_model<F>(
    home_dir: &std::path::Path,
    profile_id: &str,
    provider_id: &str,
    model_index: usize,
    mutate: F,
) -> Result<(), anyhow::Error>
where
    F: FnOnce(&mut droidgear_core::pi::PiModel),
{
    let mut profile = droidgear_core::pi::get_pi_profile_for_home(home_dir, profile_id)
        .map_err(anyhow::Error::msg)?;
    let Some(provider) = profile.providers.get_mut(provider_id) else {
        return Err(anyhow::Error::msg("Provider not found"));
    };
    let Some(model) = provider.models.get_mut(model_index) else {
        return Err(anyhow::Error::msg("Model not found"));
    };
    mutate(model);
    droidgear_core::pi::save_pi_profile_for_home(home_dir, profile).map_err(anyhow::Error::msg)
}

/// Parse an optional JSON field: empty clears it, anything else must be valid.
fn parse_optional_json(trimmed: &str) -> Result<Option<serde_json::Value>, anyhow::Error> {
    if trimmed.is_empty() {
        return Ok(None);
    }
    serde_json::from_str::<serde_json::Value>(trimmed)
        .map(Some)
        .map_err(|e| anyhow::Error::msg(format!("Invalid JSON: {e}")))
}

/// Split the combined sampling-params object into its two config fields.
#[allow(clippy::type_complexity)]
fn sampling_params_from_json(
    parsed: Option<serde_json::Value>,
) -> Result<
    (
        std::collections::HashMap<String, serde_json::Value>,
        std::collections::HashMap<String, serde_json::Value>,
    ),
    anyhow::Error,
> {
    let mut params = std::collections::HashMap::new();
    let mut by_level = std::collections::HashMap::new();
    let Some(serde_json::Value::Object(mut object)) = parsed else {
        return Ok((params, by_level));
    };
    if let Some(serde_json::Value::Object(values)) = object.remove("samplingParams") {
        params = values.into_iter().collect();
    }
    if let Some(serde_json::Value::Object(values)) = object.remove("samplingParamsByThinkingLevel")
    {
        by_level = values.into_iter().collect();
    }
    if !object.is_empty() {
        return Err(anyhow::Error::msg(
            "samplingParams JSON must only use samplingParams / samplingParamsByThinkingLevel",
        ));
    }
    Ok((params, by_level))
}

/// The saved startup selection, or the empty draft when settings.json is new.
fn pi_settings_draft(
    app: &app::App,
) -> Result<droidgear_core::pi_settings::PiSettings, anyhow::Error> {
    let status =
        droidgear_core::pi::read_pi_settings_for_home(&app.home_dir).map_err(anyhow::Error::msg)?;
    Ok(status.settings())
}

/// Save one OMP provider field through core (which also merges unknown keys and
/// reconciles model roles).
fn omp_update_provider<F>(
    home_dir: &std::path::Path,
    provider_id: &str,
    mutate: F,
) -> Result<(), anyhow::Error>
where
    F: FnOnce(&mut droidgear_core::omp::OmpCustomProvider),
{
    let current = droidgear_core::omp::read_omp_custom_providers_for_home(home_dir)
        .map_err(anyhow::Error::msg)?;
    let Some(entry) = current
        .providers
        .into_iter()
        .find(|entry| entry.provider_id == provider_id)
    else {
        return Err(anyhow::Error::msg("Provider not found"));
    };
    let mut provider = entry.config;
    mutate(&mut provider);
    droidgear_core::omp::save_omp_custom_provider_for_home(home_dir, provider_id, provider)
        .map_err(anyhow::Error::msg)?;
    Ok(())
}

/// Tell the user which model roles a models.yml write had to repair (OMP would
/// otherwise fail or silently fall back on the next start).
fn report_omp_reconcile(
    app: &mut app::App,
    reconcile: &droidgear_core::omp_roles::OmpRoleReconcile,
) {
    if !reconcile.adjusted {
        return;
    }
    let mut notes: Vec<String> = reconcile
        .adjustments
        .iter()
        .map(|adjustment| match adjustment.to.as_deref() {
            Some(to) => format!("{}: {} -> {}", adjustment.role, adjustment.from, to),
            None => format!("{}: {} cleared", adjustment.role, adjustment.from),
        })
        .collect();
    if let Some(thinking) = reconcile.thinking.as_ref() {
        notes.push(format!(
            "defaultThinkingLevel: {} -> {}",
            thinking.from, thinking.to
        ));
    }
    app.set_toast(format!("Repaired roles: {}", notes.join(" · ")), false);
}
