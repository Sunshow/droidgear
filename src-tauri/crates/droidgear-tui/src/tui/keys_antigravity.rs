use super::*;

pub(super) fn handle_antigravity_config_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Down | KeyCode::Char('j') => {
            app.antigravity_cli_field_index = app.antigravity_cli_field_index.saturating_add(1);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.antigravity_cli_field_index = app.antigravity_cli_field_index.saturating_sub(1);
        }
        KeyCode::Char('r') => refresh_antigravity_config(app),
        KeyCode::Enter | KeyCode::Char('e') | KeyCode::Char(' ') => {
            edit_antigravity_cli_field(app);
        }
        _ => {}
    }
    None
}

fn edit_antigravity_cli_field(app: &mut app::App) {
    let Some(mut cfg) = app.antigravity_config.clone() else {
        return;
    };
    let idx = app.antigravity_cli_field_index;

    let open_input = |app: &mut app::App, title: &str, current: Option<String>, field: &str| {
        app.modal = Some(app::Modal::Input {
            title: title.to_string(),
            value: current.unwrap_or_default(),
            cursor: usize::MAX,
            is_secret: false,
            action: app::InputAction::AntigravitySetCliField {
                field: field.to_string(),
            },
        });
    };

    let open_select =
        |app: &mut app::App, title: &str, options: &[&str], current: &str, field: &str| {
            let opts: Vec<String> = options.iter().map(|s| (*s).to_string()).collect();
            let index = opts.iter().position(|o| o == current).unwrap_or(0);
            app.modal = Some(app::Modal::Select {
                title: title.to_string(),
                options: opts,
                index,
                action: app::SelectAction::AntigravitySelectCliField {
                    field: field.to_string(),
                },
            });
        };

    let save_toggle = |app: &mut app::App,
                       cli: droidgear_core::antigravity::AntigravityCliSettings,
                       label: &str| {
        match droidgear_core::antigravity::save_antigravity_cli_settings_for_home(
            &app.home_dir,
            &cli,
        ) {
            Ok(()) => {
                refresh_antigravity_config(app);
                app.set_toast(format!("Updated {label}"), false);
            }
            Err(e) => app.set_toast(e, true),
        }
    };

    let open_model_select =
        |app: &mut app::App, title: &str, current: Option<String>, field: &str| {
            if app.antigravity_models.is_empty() {
                if let Ok(models) = droidgear_core::antigravity_cli::list_agy_models() {
                    app.antigravity_models = models;
                }
            }
            if app.antigravity_models.is_empty() {
                open_input(app, title, current, field);
                return;
            }
            let mut opts: Vec<String> = vec!["(unset)".to_string()];
            for m in &app.antigravity_models {
                if !opts.contains(&m.label) {
                    opts.push(m.label.clone());
                }
            }
            let current_val = current.unwrap_or_default();
            if !current_val.is_empty() && !opts.contains(&current_val) {
                opts.insert(1, current_val.clone());
            }
            let index = if current_val.is_empty() {
                0
            } else {
                opts.iter().position(|o| o == &current_val).unwrap_or(0)
            };
            app.modal = Some(app::Modal::Select {
                title: title.to_string(),
                options: opts,
                index,
                action: app::SelectAction::AntigravitySelectCliField {
                    field: field.to_string(),
                },
            });
        };

    match idx {
        0 => open_model_select(app, "Default Model", cfg.cli.model, "model"),
        1 => open_model_select(
            app,
            "Orchestrator Planner",
            cfg.cli.orchestrator_planner,
            "orchestratorPlanner",
        ),
        2 => open_model_select(
            app,
            "Orchestrator Executor",
            cfg.cli.orchestrator_executor,
            "orchestratorExecutor",
        ),
        3 => {
            let current = match cfg.cli.agent_mode.as_deref() {
                None => "(unset)",
                Some("") => "default",
                Some(v) => v,
            };
            open_select(
                app,
                "Agent Mode",
                &["(unset)", "auto", "default", "accept-edits", "plan"],
                current,
                "agentMode",
            );
        }
        4 => {
            let current = cfg
                .cli
                .tool_permission
                .as_deref()
                .unwrap_or("request-review");
            open_select(
                app,
                "Tool Permission",
                &[
                    "request-review",
                    "proceed-in-sandbox",
                    "always-proceed",
                    "strict",
                ],
                current,
                "toolPermission",
            );
        }
        5 => {
            let current = cfg
                .cli
                .artifact_review_policy
                .as_deref()
                .unwrap_or("asks-for-review");
            open_select(
                app,
                "Artifact Review Policy",
                &["asks-for-review", "agent-decides", "always-proceed"],
                current,
                "artifactReviewPolicy",
            );
        }
        6 => {
            cfg.cli.enable_terminal_sandbox = !cfg.cli.enable_terminal_sandbox;
            save_toggle(app, cfg.cli, "enableTerminalSandbox");
        }
        7 => {
            cfg.cli.allow_non_workspace_access = !cfg.cli.allow_non_workspace_access;
            save_toggle(app, cfg.cli, "allowNonWorkspaceAccess");
        }
        8 => {
            let current = cfg.cli.color_scheme.as_deref().unwrap_or("terminal");
            open_select(
                app,
                "Color Scheme",
                &[
                    "terminal",
                    "light",
                    "solarized light",
                    "colorblind-friendly light",
                    "dark",
                    "solarized dark",
                    "colorblind-friendly dark",
                    "tokyo night",
                    "adaptive",
                ],
                current,
                "colorScheme",
            );
        }
        9 => {
            let current = cfg.cli.alt_screen_mode.as_deref().unwrap_or("default");
            open_select(
                app,
                "Rendering Mode (altScreenMode)",
                &["default", "always", "never"],
                current,
                "altScreenMode",
            );
        }
        10 => {
            let current = cfg.cli.verbosity.as_deref().unwrap_or("medium");
            open_select(
                app,
                "Verbosity",
                &["high", "medium", "low"],
                current,
                "verbosity",
            );
        }
        11 => {
            let current = cfg.cli.running_light_speed.as_deref().unwrap_or("medium");
            open_select(
                app,
                "Animation Speed",
                &["fast", "medium", "slow", "off"],
                current,
                "runningLightSpeed",
            );
        }
        12 => {
            cfg.cli.show_thinking = !cfg.cli.show_thinking;
            save_toggle(app, cfg.cli, "showThinking");
        }
        13 => {
            cfg.cli.notifications = !cfg.cli.notifications;
            save_toggle(app, cfg.cli, "notifications");
        }
        14 => {
            cfg.cli.use_g1_credits = !cfg.cli.use_g1_credits;
            save_toggle(app, cfg.cli, "useG1Credits");
        }
        15 => {
            let current = cfg.cli.queued_messages.as_deref().unwrap_or("queue");
            open_select(
                app,
                "Queued Messages",
                &["queue", "send-immediately"],
                current,
                "queuedMessages",
            );
        }
        16 => {
            let current = cfg.cli.picker_grouping.as_deref().unwrap_or("none");
            open_select(
                app,
                "Picker Grouping",
                &["none", "grouped"],
                current,
                "pickerGrouping",
            );
        }
        17 => {
            let current = cfg.cli.editor_mode.as_deref().unwrap_or("default");
            open_select(
                app,
                "Editor Mode",
                &["default", "vim"],
                current,
                "editorMode",
            );
        }
        _ => {}
    }
}

pub(super) fn handle_antigravity_desktop_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Down | KeyCode::Char('j') => {
            app.antigravity_desktop_field_index =
                app.antigravity_desktop_field_index.saturating_add(1);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.antigravity_desktop_field_index =
                app.antigravity_desktop_field_index.saturating_sub(1);
        }
        KeyCode::Char('r') => refresh_antigravity_config(app),
        KeyCode::Enter | KeyCode::Char('e') | KeyCode::Char(' ') => {
            let Some(mut cfg) = app.antigravity_config.clone() else {
                return None;
            };
            let open_select =
                |app: &mut app::App, title: &str, options: &[&str], current: &str, field: &str| {
                    let opts: Vec<String> = options.iter().map(|s| (*s).to_string()).collect();
                    let index = opts.iter().position(|o| o == current).unwrap_or(0);
                    app.modal = Some(app::Modal::Select {
                        title: title.to_string(),
                        options: opts,
                        index,
                        action: app::SelectAction::AntigravitySelectDesktopField {
                            field: field.to_string(),
                        },
                    });
                };
            match app.antigravity_desktop_field_index {
                0 => {
                    let cur = cfg
                        .desktop
                        .permission_preset
                        .as_deref()
                        .unwrap_or("(unset)");
                    open_select(
                        app,
                        "Desktop Permission Preset",
                        &[
                            "(unset)",
                            "AGENT_PERMISSION_PRESET_REQUEST_REVIEW",
                            "AGENT_PERMISSION_PRESET_AUTO",
                            "AGENT_PERMISSION_PRESET_TURBO",
                        ],
                        cur,
                        "permissionPreset",
                    );
                }
                1 => {
                    let cur = cfg
                        .desktop
                        .auto_execution_policy
                        .as_deref()
                        .unwrap_or("(unset)");
                    open_select(
                        app,
                        "Auto Execution Policy",
                        &[
                            "(unset)",
                            "CASCADE_COMMANDS_AUTO_EXECUTION_OFF",
                            "CASCADE_COMMANDS_AUTO_EXECUTION_AUTO",
                            "CASCADE_COMMANDS_AUTO_EXECUTION_EAGER",
                        ],
                        cur,
                        "autoExecutionPolicy",
                    );
                }
                2 => {
                    let cur = cfg
                        .desktop
                        .non_workspace_file_access_policy
                        .as_deref()
                        .unwrap_or("(unset)");
                    open_select(
                        app,
                        "Non-Workspace File Access",
                        &[
                            "(unset)",
                            "AGENT_SETTING_POLICY_DENY",
                            "AGENT_SETTING_POLICY_ASK",
                            "AGENT_SETTING_POLICY_ALLOW",
                        ],
                        cur,
                        "nonWorkspaceFileAccessPolicy",
                    );
                }
                3 => {
                    cfg.desktop.enable_terminal_sandbox =
                        Some(!cfg.desktop.enable_terminal_sandbox.unwrap_or(false));
                    if let Err(e) =
                        droidgear_core::antigravity::save_antigravity_desktop_settings_for_home(
                            &app.home_dir,
                            &cfg.desktop,
                        )
                    {
                        app.set_toast(e, true);
                    } else {
                        refresh_antigravity_config(app);
                        app.set_toast("Updated Desktop sandbox setting", false);
                    }
                }
                4 => {
                    cfg.desktop.enable_adc = Some(!cfg.desktop.enable_adc.unwrap_or(false));
                    if let Err(e) =
                        droidgear_core::antigravity::save_antigravity_desktop_settings_for_home(
                            &app.home_dir,
                            &cfg.desktop,
                        )
                    {
                        app.set_toast(e, true);
                    } else {
                        refresh_antigravity_config(app);
                        app.set_toast("Updated Desktop ADC setting", false);
                    }
                }
                5 => {
                    app.modal = Some(app::Modal::Input {
                        title: "Remote Control Hostname (empty = unset)".to_string(),
                        value: cfg.desktop.remote_control_hostname.unwrap_or_default(),
                        cursor: usize::MAX,
                        is_secret: false,
                        action: app::InputAction::AntigravitySetDesktopRemoteHost,
                    });
                }
                _ => {}
            }
        }
        _ => {}
    }
    None
}

pub(super) fn handle_antigravity_workspaces_key(
    app: &mut app::App,
    code: KeyCode,
) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Down | KeyCode::Char('j') => {
            app.antigravity_workspaces_index = app.antigravity_workspaces_index.saturating_add(1);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.antigravity_workspaces_index = app.antigravity_workspaces_index.saturating_sub(1);
        }
        KeyCode::Char('r') => refresh_antigravity_config(app),
        KeyCode::Char('a') => {
            app.modal = Some(app::Modal::Input {
                title: "Add Trusted Workspace Path".to_string(),
                value: String::new(),
                cursor: 0,
                is_secret: false,
                action: app::InputAction::AntigravityAddWorkspace,
            });
        }
        KeyCode::Char('d') => {
            if let Some(path) = app
                .antigravity_config
                .as_ref()
                .and_then(|c| {
                    c.cli
                        .trusted_workspaces
                        .get(app.antigravity_workspaces_index)
                })
                .cloned()
            {
                app.modal = Some(app::Modal::Confirm {
                    message: format!("Remove trusted workspace '{path}'?"),
                    action: app::ConfirmAction::AntigravityDeleteWorkspace { path },
                });
            }
        }
        _ => {}
    }
    None
}

pub(super) fn handle_antigravity_permissions_key(
    app: &mut app::App,
    code: KeyCode,
) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Down | KeyCode::Char('j') => {
            app.antigravity_permissions_index = app.antigravity_permissions_index.saturating_add(1);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.antigravity_permissions_index = app.antigravity_permissions_index.saturating_sub(1);
        }
        KeyCode::Char('r') => refresh_antigravity_config(app),
        KeyCode::Char('a') => open_add_permission_modal(app, "allow"),
        KeyCode::Char('s') => open_add_permission_modal(app, "ask"),
        KeyCode::Char('x') => open_add_permission_modal(app, "deny"),
        KeyCode::Char('d') => {
            let rows = app.antigravity_permission_rows();
            if let Some((bucket, rule)) = rows.get(app.antigravity_permissions_index).cloned() {
                app.modal = Some(app::Modal::Confirm {
                    message: format!("Remove [{bucket}] rule '{rule}'?"),
                    action: app::ConfirmAction::AntigravityDeletePermission { bucket, rule },
                });
            }
        }
        _ => {}
    }
    None
}

fn open_add_permission_modal(app: &mut app::App, bucket: &str) {
    app.modal = Some(app::Modal::Input {
        title: format!("Add [{bucket}] rule (e.g. command(git status))"),
        value: String::new(),
        cursor: 0,
        is_secret: false,
        action: app::InputAction::AntigravityAddPermission {
            bucket: bucket.to_string(),
        },
    });
}

pub(super) fn handle_antigravity_mcp_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Down | KeyCode::Char('j') => {
            app.antigravity_mcp_index = app.antigravity_mcp_index.saturating_add(1);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.antigravity_mcp_index = app.antigravity_mcp_index.saturating_sub(1);
        }
        KeyCode::Char('r') => refresh_antigravity_mcp(app),
        KeyCode::Char('a') => {
            app.modal = Some(app::Modal::Input {
                title: "Add Stdio MCP: <name> <command> [args...]".to_string(),
                value: String::new(),
                cursor: 0,
                is_secret: false,
                action: app::InputAction::AntigravityAddMcpStdio,
            });
        }
        KeyCode::Char('h') => {
            app.modal = Some(app::Modal::Input {
                title: "Add HTTP MCP: <name> <https://...>".to_string(),
                value: String::new(),
                cursor: 0,
                is_secret: false,
                action: app::InputAction::AntigravityAddMcpHttp,
            });
        }
        KeyCode::Char(' ') | KeyCode::Char('t') => {
            if let Some(server) = app.antigravity_mcp_servers.get(app.antigravity_mcp_index) {
                let next_disabled = !server.config.disabled;
                match droidgear_core::antigravity_mcp::toggle_antigravity_mcp_server_for_home(
                    &app.home_dir,
                    &server.name,
                    next_disabled,
                ) {
                    Ok(()) => {
                        let name = server.name.clone();
                        refresh_antigravity_mcp(app);
                        app.set_toast(
                            format!(
                                "{name}: {}",
                                if next_disabled { "disabled" } else { "enabled" }
                            ),
                            false,
                        );
                    }
                    Err(e) => app.set_toast(e, true),
                }
            }
        }
        KeyCode::Enter | KeyCode::Char('e') => {
            if let Some(server) = app.antigravity_mcp_servers.get(app.antigravity_mcp_index) {
                return Some(Action::EditAntigravityMcp {
                    name: server.name.clone(),
                });
            }
        }
        KeyCode::Char('d') => {
            if let Some(server) = app.antigravity_mcp_servers.get(app.antigravity_mcp_index) {
                let name = server.name.clone();
                app.modal = Some(app::Modal::Confirm {
                    message: format!("Delete shared MCP server '{name}'?"),
                    action: app::ConfirmAction::AntigravityDeleteMcp { name },
                });
            }
        }
        _ => {}
    }
    None
}

pub(super) fn handle_antigravity_sessions_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Down | KeyCode::Char('j') => {
            app.antigravity_sessions_index = app.antigravity_sessions_index.saturating_add(1);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            app.antigravity_sessions_index = app.antigravity_sessions_index.saturating_sub(1);
        }
        KeyCode::Char('r') => refresh_antigravity_sessions(app),
        KeyCode::Char('f') => {
            app.antigravity_sessions_filter = match app.antigravity_sessions_filter.as_str() {
                "all" => "cli".to_string(),
                "cli" => "desktop".to_string(),
                _ => "all".to_string(),
            };
            app.antigravity_sessions_index = 0;
        }
        KeyCode::Char('s') => {
            app.antigravity_hide_subagents = !app.antigravity_hide_subagents;
            app.antigravity_sessions_index = 0;
        }
        KeyCode::Enter | KeyCode::Char('v') => {
            let filtered = app.antigravity_filtered_sessions();
            if let Some(session) = filtered.get(app.antigravity_sessions_index) {
                return Some(Action::ViewAntigravitySession {
                    id: session.id.clone(),
                    source: session.source.clone(),
                    include_tools: false,
                });
            }
        }
        KeyCode::Char('V') => {
            let filtered = app.antigravity_filtered_sessions();
            if let Some(session) = filtered.get(app.antigravity_sessions_index) {
                return Some(Action::ViewAntigravitySession {
                    id: session.id.clone(),
                    source: session.source.clone(),
                    include_tools: true,
                });
            }
        }
        KeyCode::Char('e') => {
            let target = app
                .antigravity_filtered_sessions()
                .get(app.antigravity_sessions_index)
                .map(|s| (s.id.clone(), s.source.clone(), s.title.clone()));
            if let Some((id, source, title)) = target {
                keys_session_export::open_single_session_export(
                    app,
                    droidgear_core::session_export::SessionExportTool::Antigravity,
                    &id,
                    Some(&source),
                    Some(&title),
                );
            }
        }
        KeyCode::Char('E') => {
            keys_session_export::open_batch_session_export(
                app,
                droidgear_core::session_export::SessionExportTool::Antigravity,
            );
        }
        KeyCode::Char('l') | KeyCode::Char('L') => {
            let filtered = app.antigravity_filtered_sessions();
            if let Some(session) = filtered.get(app.antigravity_sessions_index) {
                if session.source == "cli" {
                    return Some(Action::RunAntigravityCli {
                        conversation_id: Some(session.id.clone()),
                    });
                }
                app.set_toast("Only CLI sessions can be resumed via agy --resume", true);
            }
        }
        _ => {}
    }
    None
}

pub(super) fn handle_antigravity_cli_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Char('r') => refresh_antigravity_cli(app),
        KeyCode::Char('u') => match droidgear_core::antigravity_cli::get_agy_quota_usage() {
            Ok(usage) => {
                app.antigravity_quota = Some(usage);
                app.set_toast("Quota refreshed", false);
            }
            Err(e) => app.set_toast(e, true),
        },
        KeyCode::Char('m') => match droidgear_core::antigravity_cli::list_agy_models() {
            Ok(models) => {
                let count = models.len();
                app.antigravity_models = models;
                app.set_toast(format!("Loaded {count} models"), false);
            }
            Err(e) => app.set_toast(e, true),
        },
        KeyCode::Enter | KeyCode::Char('l') => {
            return Some(Action::RunAntigravityCli {
                conversation_id: None,
            });
        }
        _ => {}
    }
    None
}
