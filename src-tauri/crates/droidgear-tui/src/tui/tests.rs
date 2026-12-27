use super::*;
use crate::tui::utils::{
    format_claude_temporary_run_preview, load_droid_run_preferences_from_path,
    preview_codex_temporary_run, preview_droid_run,
};
use crossterm::event::KeyCode;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

/// A field index, the input action it must open and the value it must carry.
type InputActionExpectation<'a> = (usize, fn(&app::InputAction) -> bool, &'a str);

fn write_file(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
    std::fs::write(path, contents).unwrap();
}

#[test]
fn claude_screen_is_in_claude_nav_group() {
    let group = app::App::group_of_screen(app::Screen::ClaudeSettings)
        .expect("ClaudeSettings should be a nav item");
    assert_eq!(app::App::nav_groups()[group].label, "Claude");
    assert!(app::App::nav_targets()
        .iter()
        .any(|(label, screen)| label == "claude" && *screen == app::Screen::ClaudeSettings));
}

#[test]
fn claude_app_state_initializes_correctly() {
    use std::path::PathBuf;
    let app = app::App::new(PathBuf::from("/tmp/test-home"));
    assert!(app.claude_files.is_empty());
    assert_eq!(app.claude_index, 0);
    assert!(app.claude_detail_name.is_none());
    assert!(app.claude_detail_json.is_none());
    assert_eq!(app.claude_detail_field_index, 0);
}

#[test]
fn claude_clamp_indices_does_not_panic_on_empty_files() {
    use std::path::PathBuf;
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.clamp_indices();
    assert_eq!(app.claude_index, 0);
}

#[test]
fn claude_run_action_variant_exists() {
    let action = super::Action::RunClaudeRun {
        name: "my-settings".to_string(),
        skip_dangerous: false,
    };

    match action {
        super::Action::RunClaudeRun {
            name,
            skip_dangerous,
        } => {
            assert_eq!(name, "my-settings");
            assert!(!skip_dangerous);
        }
        _ => panic!("expected RunClaudeRun action"),
    }
}

fn claude_file(name: &str) -> droidgear_core::claude_settings_files::ClaudeSettingsFileInfo {
    use droidgear_core::claude_settings_files::ClaudeSettingsFileInfo;
    ClaudeSettingsFileInfo {
        name: name.to_string(),
        path: format!("/tmp/{name}.json"),
        is_global: false,
        is_active: true,
        exists: true,
    }
}

#[test]
fn claude_list_t_key_routes_through_run_action() {
    use std::path::PathBuf;

    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.claude_files = vec![claude_file("my-settings")];

    let action = super::keys_claude::handle_claude_key(&mut app, KeyCode::Char('t'));

    match action {
        Some(super::Action::RunClaudeRun {
            name,
            skip_dangerous,
        }) => {
            assert_eq!(name, "my-settings");
            assert!(!skip_dangerous, "t should run without skip permissions");
        }
        other => panic!("expected RunClaudeRun action, got {other:?}"),
    }
}

#[test]
fn claude_list_uppercase_t_key_routes_through_skip_run() {
    use std::path::PathBuf;

    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.claude_files = vec![claude_file("my-settings")];

    let action = super::keys_claude::handle_claude_key(&mut app, KeyCode::Char('T'));

    match action {
        Some(super::Action::RunClaudeRun {
            name,
            skip_dangerous,
        }) => {
            assert_eq!(name, "my-settings");
            assert!(skip_dangerous, "T should run with skip permissions");
        }
        other => panic!("expected RunClaudeRun action, got {other:?}"),
    }
}

#[test]
fn claude_list_t_key_is_blocked_when_file_disables_skip_permissions() {
    let home = TempDir::new().unwrap();
    let mut app = app::App::new(home.path().to_path_buf());
    app.claude_files = vec![claude_file("no-skip")];
    // The guard reads the file from disk; write one that disables bypass.
    write_file(
        &home.path().join(".droidgear/claude-settings/no-skip.json"),
        r#"{"disableBypassPermissionsMode":"disable"}"#,
    );

    let action = super::keys_claude::handle_claude_key(&mut app, KeyCode::Char('T'));
    assert!(action.is_none(), "T should be blocked by the disable flag");
    assert!(
        app.toast_message().contains("disabled"),
        "expected a toast explaining the block, got {:?}",
        app.toast_message()
    );
}

#[test]
fn claude_list_s_key_sets_active_custom_file() {
    use std::path::PathBuf;

    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.claude_files = vec![claude_file("work"), claude_file("personal")];

    let action = super::keys_claude::handle_claude_key(&mut app, KeyCode::Char('s'));

    match action {
        Some(super::Action::SetActiveClaudeSettingsFile { name }) => {
            assert_eq!(name.as_deref(), Some("work"));
        }
        other => panic!("expected SetActiveClaudeSettingsFile action, got {other:?}"),
    }
}

#[test]
fn claude_detail_escape_with_dirty_edits_asks_for_confirmation() {
    use std::path::PathBuf;

    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.claude_detail_name = Some("work".to_string());
    app.claude_detail_json = Some(serde_json::json!({"env": {}}));
    app.claude_detail_dirty = true;
    app.screen = app::Screen::ClaudeSettingsDetail;

    super::keys_claude::handle_claude_settings_detail_key(&mut app, KeyCode::Esc);

    match app.modal {
        Some(app::Modal::Confirm {
            action: app::ConfirmAction::ClaudeSettingsDiscardDetail,
            ..
        }) => {}
        other => panic!("expected discard-confirm modal, got {other:?}"),
    }
    // Still on the detail screen until the user confirms.
    assert_eq!(app.screen, app::Screen::ClaudeSettingsDetail);
}

#[test]
fn claude_detail_escape_without_dirty_edits_exits() {
    use std::path::PathBuf;

    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.claude_detail_name = Some("work".to_string());
    app.claude_detail_json = Some(serde_json::json!({"env": {}}));
    app.claude_detail_dirty = false;
    app.screen = app::Screen::ClaudeSettingsDetail;

    super::keys_claude::handle_claude_settings_detail_key(&mut app, KeyCode::Esc);

    assert_eq!(app.screen, app::Screen::ClaudeSettings);
    assert!(app.claude_detail_name.is_none());
}

#[test]
fn claude_detail_i_key_opens_channel_import_select() {
    let home = TempDir::new().unwrap();
    // The `i` key refreshes channels from disk, so write a real channels.json.
    write_file(
        &home.path().join(".droidgear/channels.json"),
        r#"[{"id":"c1","name":"My Proxy","type":"general","baseUrl":"https://proxy.example.com","enabled":true,"createdAt":0}]"#,
    );
    let mut app = app::App::new(home.path().to_path_buf());
    app.claude_detail_name = Some("work".to_string());
    app.claude_detail_json = Some(serde_json::json!({"env": {}}));

    super::keys_claude::handle_claude_settings_detail_key(&mut app, KeyCode::Char('i'));

    match app.modal {
        Some(app::Modal::Select {
            action: app::SelectAction::ClaudeSettingsImportChannel,
            options,
            ..
        }) => {
            assert!(options.iter().any(|o| o.contains("My Proxy")));
        }
        other => panic!("expected channel-import select modal, got {other:?}"),
    }
}

#[test]
fn claude_detail_i_key_with_no_channels_shows_toast() {
    use std::path::PathBuf;

    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.claude_detail_name = Some("work".to_string());
    app.claude_detail_json = Some(serde_json::json!({"env": {}}));

    super::keys_claude::handle_claude_settings_detail_key(&mut app, KeyCode::Char('i'));

    assert!(app.modal.is_none(), "no channels should not open a modal");
    assert!(
        app.toast_message().contains("No enabled channels"),
        "expected a toast, got {:?}",
        app.toast_message()
    );
}

#[test]
fn claude_detail_t_key_auto_saves_dirty_edits() {
    let home = TempDir::new().unwrap();
    write_file(&home.path().join(".claude/settings.json"), "{}");
    write_file(
        &home.path().join(".droidgear/claude-settings/work.json"),
        r#"{"env":{"ANTHROPIC_MODEL":"claude-sonnet-4-5"}}"#,
    );
    let mut app = app::App::new(home.path().to_path_buf());
    app.claude_detail_name = Some("work".to_string());
    app.claude_detail_json = Some(serde_json::json!({
        "env": {"ANTHROPIC_MODEL": "claude-sonnet-4-5", "ANTHROPIC_BASE_URL": "https://x"}
    }));
    app.claude_detail_dirty = true;

    let action =
        super::keys_claude::handle_claude_settings_detail_key(&mut app, KeyCode::Char('t'));

    match action {
        Some(super::Action::RunClaudeRun { name, .. }) => assert_eq!(name, "work"),
        other => panic!("expected RunClaudeRun action, got {other:?}"),
    }
    assert!(!app.claude_detail_dirty, "auto-save should clear dirty");
    let saved =
        droidgear_core::claude_settings_files::read_settings_file_for_home(home.path(), "work")
            .unwrap();
    assert_eq!(
        saved["env"]["ANTHROPIC_BASE_URL"],
        serde_json::Value::String("https://x".to_string())
    );
}

#[test]
fn claude_detail_field_cursor_can_reach_auto_compact_window() {
    use std::path::PathBuf;

    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.claude_detail_field_index = app::CLAUDE_DETAIL_FIELD_COUNT - 1;
    app.clamp_indices();
    assert_eq!(
        app.claude_detail_field_index,
        app::CLAUDE_DETAIL_FIELD_COUNT - 1,
        "the last Claude detail row must stay selectable"
    );
}

#[test]
fn claude_detail_enter_on_auto_compact_window_prefills_the_stored_value() {
    use std::path::PathBuf;

    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.claude_detail_name = Some("work".to_string());
    app.claude_detail_json = Some(serde_json::json!({"autoCompactWindow": 500000}));
    app.claude_detail_field_index = 14;

    super::keys_claude::handle_claude_settings_detail_key(&mut app, KeyCode::Enter);

    match app.modal {
        Some(app::Modal::Input { value, action, .. }) => {
            assert_eq!(value, "500000");
            assert!(matches!(
                action,
                app::InputAction::ClaudeSettingsEditField { field_index: 14 }
            ));
        }
        other => panic!("expected auto-compact input modal, got {other:?}"),
    }
}

#[test]
fn claude_auto_compact_window_edit_sets_clears_and_validates() {
    use std::path::PathBuf;

    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.claude_detail_json = Some(serde_json::json!({"env": {}}));
    let action = || app::InputAction::ClaudeSettingsEditField { field_index: 14 };

    super::modal::run_input_action(&mut app, action(), "500000".to_string()).unwrap();
    assert_eq!(
        app.claude_detail_json.as_ref().unwrap()["autoCompactWindow"],
        serde_json::json!(500000)
    );
    assert!(app.claude_detail_dirty);

    // Out-of-range and non-numeric values are rejected without touching JSON.
    assert!(super::modal::run_input_action(&mut app, action(), "200".to_string()).is_err());
    assert!(super::modal::run_input_action(&mut app, action(), "500k".to_string()).is_err());
    assert_eq!(
        app.claude_detail_json.as_ref().unwrap()["autoCompactWindow"],
        serde_json::json!(500000)
    );

    // An empty value removes the key so Claude Code uses the model default.
    super::modal::run_input_action(&mut app, action(), String::new()).unwrap();
    assert!(app
        .claude_detail_json
        .as_ref()
        .unwrap()
        .get("autoCompactWindow")
        .is_none());
}

#[test]
fn normalize_factory_models_sets_index_and_id() {
    let mut models = vec![
        droidgear_core::factory_settings::CustomModel {
            model: "m1".to_string(),
            id: None,
            index: None,
            display_name: Some("My Model".to_string()),
            base_url: "https://api.example.test".to_string(),
            api_key: "sk-test".to_string(),
            provider: droidgear_core::factory_settings::Provider::Openai,
            max_output_tokens: None,
            no_image_support: None,
            extra_args: None,
            extra_headers: None,
        },
        droidgear_core::factory_settings::CustomModel {
            model: "m2".to_string(),
            id: None,
            index: None,
            display_name: None,
            base_url: "https://api.example.test".to_string(),
            api_key: "sk-test".to_string(),
            provider: droidgear_core::factory_settings::Provider::Openai,
            max_output_tokens: None,
            no_image_support: None,
            extra_args: None,
            extra_headers: None,
        },
    ];

    normalize_factory_models(&mut models);

    assert_eq!(models[0].index, Some(0));
    assert_eq!(models[0].id.as_deref(), Some("custom:My Model-0"));
    assert_eq!(models[1].index, Some(1));
    assert_eq!(models[1].id.as_deref(), Some("custom:m2-1"));
}

#[test]
fn hermes_screen_is_in_hermes_nav_group() {
    let group =
        app::App::group_of_screen(app::Screen::Hermes).expect("Hermes should be a nav item");
    assert_eq!(app::App::nav_groups()[group].label, "Hermes");
}

#[test]
fn hermes_app_state_initializes_correctly() {
    use std::path::PathBuf;
    let app = app::App::new(PathBuf::from("/tmp/test-home"));
    assert!(app.hermes_profiles.is_empty());
    assert!(app.hermes_active_id.is_none());
    assert_eq!(app.hermes_index, 0);
    assert!(app.hermes_detail_id.is_none());
    assert!(app.hermes_detail.is_none());
    assert_eq!(app.hermes_detail_field_index, 0);
    assert_eq!(app.hermes_provider_field_index, 0);
}

#[test]
fn hermes_clamp_indices_does_not_panic_on_empty_profiles() {
    use std::path::PathBuf;
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    // Should not panic when hermes_profiles is empty
    app.clamp_indices();
    assert_eq!(app.hermes_index, 0);
}

#[test]
fn sanitize_terminal_for_direct_exec_is_callable() {
    super::utils::sanitize_terminal_for_direct_exec().unwrap();
}

#[test]
fn pi_is_in_pi_nav_group() {
    let group = app::App::group_of_screen(app::Screen::Pi).expect("Pi should be a nav item");
    assert_eq!(app::App::nav_groups()[group].label, "Pi");
    assert!(app::App::nav_groups()[group]
        .items
        .iter()
        .any(|(label, screen)| *label == "Sessions" && *screen == app::Screen::PiSessions));
}

#[test]
fn pi_app_state_initializes_correctly() {
    use std::path::PathBuf;
    let app = app::App::new(PathBuf::from("/tmp/test-home"));
    assert!(app.pi_profiles.is_empty());
    assert!(app.pi_active_id.is_none());
    assert_eq!(app.pi_index, 0);
    assert!(app.pi_detail_id.is_none());
    assert!(app.pi_detail.is_none());
    assert_eq!(app.pi_detail_field_index, 0);
    assert_eq!(app.pi_provider_index, 0);
    assert_eq!(app.pi_provider_field_index, 0);
    assert_eq!(app.pi_model_index, 0);
    assert_eq!(app.pi_model_field_index, 0);
    assert!(app.pi_sessions.is_empty());
    assert_eq!(app.pi_sessions_index, 0);
}

#[test]
fn pi_clamp_indices_does_not_panic_on_empty_profiles() {
    use std::path::PathBuf;
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.clamp_indices();
    assert_eq!(app.pi_index, 0);
}

#[test]
fn pi_provider_t_key_routes_through_test_action() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    let provider = droidgear_core::pi::PiProviderConfig {
        api_key: Some("sk-test".to_string()),
        models: vec![droidgear_core::pi::PiModel {
            id: "test-model".to_string(),
            ..Default::default()
        }],
        ..Default::default()
    };
    app.pi_detail_id = Some("profile".to_string());
    app.pi_detail = Some(droidgear_core::pi::PiProfile {
        id: "profile".to_string(),
        name: "Profile".to_string(),
        description: None,
        created_at: "2026-01-01T00:00:00Z".to_string(),
        updated_at: "2026-01-01T00:00:00Z".to_string(),
        providers: HashMap::from([("test-provider".to_string(), provider)]),
    });

    let action = super::keys_pi::handle_pi_provider_key(&mut app, KeyCode::Char('t'));

    match action {
        Some(super::Action::TestPiProvider {
            provider_id,
            config,
        }) => {
            assert_eq!(provider_id, "test-provider");
            assert_eq!(config.models[0].id, "test-model");
        }
        other => panic!("expected TestPiProvider action, got {other:?}"),
    }
}

#[test]
fn pi_sessions_key_routes_view_and_delete_actions() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.pi_sessions = vec![droidgear_core::pi_sessions::PiSessionSummary {
        id: "session".to_string(),
        title: "Session".to_string(),
        project: "/tmp/project".to_string(),
        model: "model".to_string(),
        model_provider: "provider".to_string(),
        modified_at: 0.0,
        message_count: 1,
        token_usage: droidgear_core::pi_sessions::PiTokenUsage::default(),
        path: "/tmp/session.jsonl".to_string(),
    }];

    let view = super::keys_pi_sessions::handle_pi_sessions_key(&mut app, KeyCode::Enter);
    assert!(matches!(view, Some(super::Action::ViewPiSession { .. })));

    super::keys_pi_sessions::handle_pi_sessions_key(&mut app, KeyCode::Char('d'));
    assert!(matches!(
        app.modal,
        Some(app::Modal::Confirm {
            action: app::ConfirmAction::PiSessionDelete { .. },
            ..
        })
    ));
}

#[test]
fn dsh_is_in_dsh_nav_group() {
    for screen in [
        app::Screen::DshDesktop,
        app::Screen::DshWeb,
        app::Screen::DshSessions,
    ] {
        let group = app::App::group_of_screen(screen).expect("Dsh screens should be nav items");
        assert_eq!(app::App::nav_groups()[group].label, "Dsh");
    }
    let group = app::App::group_of_screen(app::Screen::DshSessions)
        .expect("DshSessions should be a nav item");
    assert!(app::App::nav_groups()[group]
        .items
        .iter()
        .any(|(label, screen)| *label == "Sessions" && *screen == app::Screen::DshSessions));
}

#[test]
fn dsh_app_state_initializes_correctly() {
    use std::path::PathBuf;
    let app = app::App::new(PathBuf::from("/tmp/test-home"));
    assert!(app.dsh_providers.is_empty());
    assert_eq!(app.dsh_index, 0);
    assert!(app.dsh_provider_id.is_none());
    assert_eq!(app.dsh_provider_field_index, 0);
    assert_eq!(app.dsh_model_index, 0);
    assert_eq!(app.dsh_model_field_index, 0);
    assert!(app.dsh_sessions.is_empty());
    assert_eq!(app.dsh_sessions_index, 0);
}

#[test]
fn dsh_provider_f_key_routes_through_fetch_action() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.dsh_provider_id = Some("test-provider".to_string());
    app.dsh_providers = vec![(
        "test-provider".to_string(),
        droidgear_core::dsh::DshProviderConfig {
            base_url: Some("https://example.com/v1".to_string()),
            api_key_env: Some("TEST_API_KEY".to_string()),
            ..Default::default()
        },
    )];

    let action = super::keys_dsh::handle_dsh_provider_key(&mut app, KeyCode::Char('f'));

    match action {
        Some(super::Action::FetchDshModels { provider_id }) => {
            assert_eq!(provider_id, "test-provider");
        }
        other => panic!("expected FetchDshModels action, got {other:?}"),
    }
}

#[test]
fn dsh_sessions_key_routes_view_and_delete_actions() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.dsh_sessions = vec![droidgear_core::dsh_sessions::DshSessionSummary {
        id: "session".to_string(),
        title: "Session".to_string(),
        project: "/tmp/project".to_string(),
        model: "model".to_string(),
        model_provider: "provider".to_string(),
        modified_at: 0.0,
        token_usage: droidgear_core::dsh_sessions::DshTokenUsage::default(),
        path: "/tmp/session.v4.jsonl.zstd".to_string(),
    }];

    let view = super::keys_dsh_sessions::handle_dsh_sessions_key(&mut app, KeyCode::Enter);
    assert!(matches!(view, Some(super::Action::ViewDshSession { .. })));

    super::keys_dsh_sessions::handle_dsh_sessions_key(&mut app, KeyCode::Char('d'));
    assert!(matches!(
        app.modal,
        Some(app::Modal::Confirm {
            action: app::ConfirmAction::DshSessionDelete { .. },
            ..
        })
    ));
}

#[test]
fn omp_is_in_omp_nav_group() {
    let group = app::App::group_of_screen(app::Screen::Omp).expect("Omp should be a nav item");
    assert_eq!(app::App::nav_groups()[group].label, "OMP");
}

#[test]
fn omp_app_state_initializes_correctly() {
    use std::path::PathBuf;
    let app = app::App::new(PathBuf::from("/tmp/test-home"));
    assert!(app.omp_profiles.is_empty());
    assert!(app.omp_active_id.is_none());
    assert_eq!(app.omp_index, 0);
    assert!(app.omp_detail_id.is_none());
    assert!(app.omp_detail.is_none());
    assert_eq!(app.omp_detail_field_index, 0);
}

#[test]
fn omp_clamp_indices_does_not_panic_on_empty_profiles() {
    use std::path::PathBuf;
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.clamp_indices();
    assert_eq!(app.omp_index, 0);
}

#[test]
fn omp_profile_fields_cover_every_role_plus_thinking_and_presets() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    let mut roles = droidgear_core::omp::OmpModelRoles::default();
    droidgear_core::omp_roles::set_role_value(&mut roles, "judge", Some("acme/m1".to_string()));
    app.omp_detail = Some(droidgear_core::omp::OmpProfile {
        id: "profile".to_string(),
        name: "Profile".to_string(),
        description: None,
        created_at: "2026-01-01T00:00:00Z".to_string(),
        updated_at: "2026-01-01T00:00:00Z".to_string(),
        model_roles: roles,
        default_thinking_level: Some("high".to_string()),
        model_presets: None,
    });

    // Index 2 is the first role, so "judge" (the 15th) sits at 16.
    app.omp_detail_field_index = 16;
    super::keys_omp::handle_omp_profile_key(&mut app, KeyCode::Char('e'));
    match app.modal.take() {
        Some(app::Modal::Input {
            action: app::InputAction::OmpUpdateModelRole { role },
            value,
            ..
        }) => {
            assert_eq!(role, "judge");
            assert_eq!(value, "acme/m1");
        }
        other => panic!("expected the judge role editor, got {other:?}"),
    }

    app.omp_detail_field_index = 17;
    super::keys_omp::handle_omp_profile_key(&mut app, KeyCode::Char('e'));
    match app.modal.take() {
        Some(app::Modal::Input { action, value, .. }) => {
            assert!(matches!(
                action,
                app::InputAction::OmpUpdateDefaultThinkingLevel
            ));
            assert_eq!(value, "high");
        }
        other => panic!("expected the thinking-level editor, got {other:?}"),
    }

    app.omp_detail_field_index = 18;
    super::keys_omp::handle_omp_profile_key(&mut app, KeyCode::Char('e'));
    assert!(matches!(
        app.modal.take(),
        Some(app::Modal::Input {
            action: app::InputAction::OmpUpdateModelPresets,
            ..
        })
    ));
}

#[test]
fn pi_model_fields_cover_the_upstream_additions() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.pi_detail_id = Some("profile".to_string());
    app.pi_detail = Some(droidgear_core::pi::PiProfile {
        id: "profile".to_string(),
        name: "Profile".to_string(),
        description: None,
        created_at: "2026-01-01T00:00:00Z".to_string(),
        updated_at: "2026-01-01T00:00:00Z".to_string(),
        providers: HashMap::from([(
            "provider".to_string(),
            droidgear_core::pi::PiProviderConfig {
                name: Some("Acme".to_string()),
                models: vec![droidgear_core::pi::PiModel {
                    id: "m1".to_string(),
                    model_type: Some("chat".to_string()),
                    base_url: Some("https://acme.test".to_string()),
                    ..Default::default()
                }],
                ..Default::default()
            },
        )]),
    });
    app.pi_provider_index = 0;

    let expectations: [InputActionExpectation; 6] = [
        (
            7,
            |action| matches!(action, app::InputAction::PiSetModelType { .. }),
            "chat",
        ),
        (
            8,
            |action| matches!(action, app::InputAction::PiSetModelApi { .. }),
            "",
        ),
        (
            9,
            |action| matches!(action, app::InputAction::PiSetModelBaseUrl { .. }),
            "https://acme.test",
        ),
        (
            10,
            |action| matches!(action, app::InputAction::PiSetModelInputLimits { .. }),
            "",
        ),
        (
            11,
            |action| matches!(action, app::InputAction::PiSetModelPromptCache { .. }),
            "",
        ),
        (
            12,
            |action| matches!(action, app::InputAction::PiSetModelSamplingParams { .. }),
            "",
        ),
    ];
    for (field_index, matches_action, expected_value) in expectations {
        app.pi_model_field_index = field_index;
        super::keys_pi::handle_pi_model_key(&mut app, KeyCode::Char('e'));
        match app.modal.take() {
            Some(app::Modal::Input { action, value, .. }) => {
                assert!(
                    matches_action(&action),
                    "field {field_index} routed to {action:?}"
                );
                assert_eq!(value, expected_value, "field {field_index} value");
            }
            other => panic!("expected an input for field {field_index}, got {other:?}"),
        }
    }
}

#[test]
fn pi_profile_list_opens_the_startup_model_editor() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.pi_profiles = vec![droidgear_core::pi::PiProfile {
        id: "profile".to_string(),
        name: "Profile".to_string(),
        description: None,
        created_at: "2026-01-01T00:00:00Z".to_string(),
        updated_at: "2026-01-01T00:00:00Z".to_string(),
        providers: HashMap::new(),
    }];

    super::keys_pi::handle_pi_key(&mut app, KeyCode::Char('D'));
    assert!(matches!(
        app.modal.take(),
        Some(app::Modal::Input {
            action: app::InputAction::PiSetDefaultProvider,
            ..
        })
    ));
    super::keys_pi::handle_pi_key(&mut app, KeyCode::Char('M'));
    assert!(matches!(
        app.modal.take(),
        Some(app::Modal::Input {
            action: app::InputAction::PiSetDefaultModel,
            ..
        })
    ));
    super::keys_pi::handle_pi_key(&mut app, KeyCode::Char('T'));
    assert!(matches!(
        app.modal.take(),
        Some(app::Modal::Input {
            action: app::InputAction::PiSetDefaultThinkingLevel,
            ..
        })
    ));
    super::keys_pi::handle_pi_key(&mut app, KeyCode::Char('x'));
    assert!(matches!(
        app.modal.take(),
        Some(app::Modal::Confirm {
            action: app::ConfirmAction::PiClearDefaults,
            ..
        })
    ));
}

#[test]
fn load_droid_run_preferences_from_path_reads_nested_policy() {
    let temp = TempDir::new().unwrap();
    let prefs_path = temp.path().join("preferences.json");
    write_file(
        &prefs_path,
        r#"{
  "theme": "system",
  "droid_run": {
"disableAutoUpdateEnv": false,
"unsetAnthropicAuthToken": true
  }
}"#,
    );

    let prefs = load_droid_run_preferences_from_path(&prefs_path).unwrap();
    assert_eq!(
        prefs,
        droidgear_core::droid_runtime::DroidRunPreferences {
            disable_auto_update_env: Some(false),
            unset_anthropic_auth_token: Some(true),
        }
    );
}

#[test]
fn preview_droid_run_uses_selected_settings_path_without_dumping_contents() {
    let temp = TempDir::new().unwrap();
    let settings_path = temp.path().join(".droidgear/droid-settings/profile-a.json");
    write_file(
        &settings_path,
        r#"{"apiKey":"sk-droid-secret","model":"demo"}"#,
    );

    let preview = preview_droid_run(temp.path(), &settings_path).unwrap();

    assert!(preview.contains("Droid run preview"));
    assert!(preview.contains(settings_path.to_string_lossy().as_ref()));
    assert!(preview.contains("FACTORY_DROID_AUTO_UPDATE_ENABLED=0"));
    assert!(preview.contains("ANTHROPIC_AUTH_TOKEN"));
    assert!(!preview.contains("sk-droid-secret"));
}

#[test]
fn list_droid_run_targets_lists_global_and_custom_names() {
    let temp = TempDir::new().unwrap();
    write_file(&temp.path().join(".factory/settings.json"), "{}");
    write_file(
        &temp.path().join(".droidgear/droid-settings/profile-a.json"),
        "{}",
    );
    droidgear_core::droid_settings_files::set_active_settings_file_for_home(
        temp.path(),
        Some("profile-a".to_string()),
    )
    .unwrap();

    let output = list_droid_run_targets(temp.path()).unwrap();

    assert!(output.contains("Available Droid run targets:"));
    assert!(output.contains(" global"));
    assert!(output.contains("* profile-a"));
    assert!(output.contains("run droid <settings-name>"));
}

#[test]
fn list_codex_temporary_run_targets_lists_index_name_and_id() {
    let temp = TempDir::new().unwrap();
    droidgear_core::codex::save_codex_profile_for_home(
        temp.path(),
        droidgear_core::codex::CodexProfile {
            id: "profile-a".to_string(),
            name: "Alpha".to_string(),
            description: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            providers: HashMap::new(),
            model_provider: "openai".to_string(),
            model: "gpt-5".to_string(),
            model_reasoning_effort: None,
            api_key: None,
            api_key_model_discovery: false,
            auth_profile_name: None,
        },
    )
    .unwrap();
    droidgear_core::codex::save_codex_profile_for_home(
        temp.path(),
        droidgear_core::codex::CodexProfile {
            id: "profile-b".to_string(),
            name: "Beta".to_string(),
            description: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            providers: HashMap::new(),
            model_provider: "openai".to_string(),
            model: "gpt-5".to_string(),
            model_reasoning_effort: None,
            api_key: None,
            api_key_model_discovery: false,
            auth_profile_name: None,
        },
    )
    .unwrap();
    droidgear_core::codex::apply_codex_profile_for_home(temp.path(), "profile-b").unwrap();

    let output = list_codex_temporary_run_targets(temp.path()).unwrap();

    assert!(output.contains("Available Codex run targets:"));
    assert!(output.contains("1. Alpha [id: profile-a]"));
    assert!(output.contains("* 2. Beta [id: profile-b]"));
    assert!(output.contains("run codex <index|name|id>"));
}

#[test]
fn preview_codex_temporary_run_lists_secret_keys_without_secret_values() {
    let temp = TempDir::new().unwrap();
    droidgear_core::codex::save_codex_profile_for_home(
        temp.path(),
        droidgear_core::codex::CodexProfile {
            id: "profile-a".to_string(),
            name: "Alpha".to_string(),
            description: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            providers: HashMap::new(),
            model_provider: "custom".to_string(),
            model: "gpt-5".to_string(),
            model_reasoning_effort: None,
            api_key: Some("sk-secret".to_string()),
            api_key_model_discovery: false,
            auth_profile_name: None,
        },
    )
    .unwrap();

    let output = preview_codex_temporary_run(temp.path(), "profile-a").unwrap();

    assert!(output.contains("Codex temporary run preview"));
    assert!(output.contains("Runtime CODEX_HOME:"));
    assert!(output.contains("Secret environment keys:"));
    assert!(output.contains("(none)"));
    assert!(!output.contains("sk-secret"));
}

#[test]
fn codex_set_provider_context_window_links_auto_compact_preset() {
    let temp = TempDir::new().unwrap();
    let mut providers = HashMap::new();
    providers.insert(
        "custom".to_string(),
        droidgear_core::codex::CodexProviderConfig {
            name: Some("Custom".to_string()),
            base_url: None,
            wire_api: Some("responses".to_string()),
            requires_openai_auth: Some(false),
            env_key: None,
            env_key_instructions: None,
            http_headers: None,
            query_params: None,
            model: Some("gpt-5.6-sol".to_string()),
            model_reasoning_effort: None,
            model_context_window: None,
            model_auto_compact_token_limit: None,
            api_key: None,
        },
    );
    droidgear_core::codex::save_codex_profile_for_home(
        temp.path(),
        droidgear_core::codex::CodexProfile {
            id: "profile-a".to_string(),
            name: "Alpha".to_string(),
            description: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            providers,
            model_provider: "custom".to_string(),
            model: "gpt-5.6-sol".to_string(),
            model_reasoning_effort: None,
            api_key: None,
            api_key_model_discovery: false,
            auth_profile_name: None,
        },
    )
    .unwrap();

    let set_context_window = |app: &mut app::App, value: &str| {
        modal::run_input_action(
            app,
            app::InputAction::CodexSetProviderContextWindow {
                profile_id: "profile-a".to_string(),
                provider_id: "custom".to_string(),
            },
            value.to_string(),
        )
        .unwrap();
    };
    let get_provider = |home: &Path| {
        droidgear_core::codex::get_codex_profile_for_home(home, "profile-a")
            .unwrap()
            .providers
            .get("custom")
            .cloned()
            .unwrap()
    };

    let mut app = app::App::new(temp.path().to_path_buf());

    // 272K tier links the 250K auto-compact preset.
    set_context_window(&mut app, "272000");
    let provider = get_provider(temp.path());
    assert_eq!(provider.model_context_window, Some(272_000));
    assert_eq!(provider.model_auto_compact_token_limit, Some(250_000));

    // 1M tier links the 900K auto-compact preset.
    set_context_window(&mut app, "1000000");
    let provider = get_provider(temp.path());
    assert_eq!(provider.model_context_window, Some(1_000_000));
    assert_eq!(provider.model_auto_compact_token_limit, Some(900_000));

    // A non-preset window keeps the previously picked compact limit.
    set_context_window(&mut app, "300000");
    let provider = get_provider(temp.path());
    assert_eq!(provider.model_context_window, Some(300_000));
    assert_eq!(provider.model_auto_compact_token_limit, Some(900_000));
}

#[test]
fn list_claude_temporary_run_targets_lists_index_name_and_id() {
    let temp = TempDir::new().unwrap();
    let settings_dir = temp.path().join(".droidgear").join("claude-settings");
    std::fs::create_dir_all(&settings_dir).unwrap();

    // Create two settings files
    let alpha_path = settings_dir.join("Alpha.json");
    std::fs::write(&alpha_path, "{}").unwrap();
    let beta_path = settings_dir.join("Beta.json");
    std::fs::write(&beta_path, "{}").unwrap();

    // Set Beta as active
    droidgear_core::claude_settings_files::set_active_settings_file_for_home(
        temp.path(),
        Some("Beta".to_string()),
    )
    .unwrap();

    let output = list_claude_temporary_run_targets(temp.path()).unwrap();

    assert!(output.contains("Available Claude settings files:"));
    assert!(output.contains("Alpha"));
    assert!(output.contains("Beta"));
    assert!(output.contains("(global)"));
    assert!(output.contains("run claude -n <name>"));
    assert!(output.contains("run claude --preview -n <name>"));
}

#[test]
fn format_claude_temporary_run_preview_includes_overlay_and_sensitive_notice() {
    let preview = droidgear_core::claude_runtime::ClaudeTemporaryRunDebugPreview {
        profile_id: "profile-a".to_string(),
        profile_name: "Alpha".to_string(),
        program: "/tmp/droidgear-launcher".to_string(),
        args: vec![
            "__droidgear_internal".to_string(),
            "claude-launcher".to_string(),
        ],
        child_program: "claude".to_string(),
        child_args: Vec::new(),
        live_config_dir: "/tmp/demo-home/.claude".to_string(),
        inherited_env_file_source: Some("/tmp/demo-home/inherited.env".to_string()),
        env: vec![
            (
                "CLAUDE_CONFIG_DIR".to_string(),
                "/tmp/demo-home/.claude".to_string(),
            ),
            (
                "CLAUDE_ENV_FILE".to_string(),
                "<runtime copy written at launch>".to_string(),
            ),
        ],
        unset_env: vec![
            "ANTHROPIC_AUTH_TOKEN".to_string(),
            "ANTHROPIC_MODEL".to_string(),
        ],
        secret_env_keys: vec!["DROIDGEAR_INTERNAL_CLAUDE_RUNTIME_JSON".to_string()],
        warnings: vec!["example warning".to_string()],
        settings_overlay_json: "{\n  \"env\": {\n    \"ANTHROPIC_AUTH_TOKEN\": \"token-a\"\n  }\n}"
            .to_string(),
    };

    let output = format_claude_temporary_run_preview(&preview);

    assert!(output.contains("Claude temporary run preview"));
    assert!(output.contains("Sensitive preview:"));
    assert!(output.contains("Alpha [id: profile-a]"));
    assert!(output.contains("/tmp/demo-home/inherited.env"));
    assert!(output.contains("claude-launcher"));
    assert!(output.contains("DROIDGEAR_INTERNAL_CLAUDE_RUNTIME_JSON"));
    assert!(output.contains("ANTHROPIC_AUTH_TOKEN"));
    assert!(output.contains("token-a"));
    assert!(output.contains("example warning"));
}

// --- Navigation grouping ---

// --- MiniMax ---

fn minimax_test_provider() -> droidgear_core::minimax::MinimaxProvider {
    let mut models = std::collections::BTreeMap::new();
    models.insert(
        "model-a".to_string(),
        droidgear_core::minimax::MinimaxModel {
            name: Some("Model A".to_string()),
            enabled: Some(true),
            limit: Some(droidgear_core::minimax::MinimaxModelLimit {
                context: Some(32_000),
                output: Some(2_048),
                extra: Default::default(),
            }),
            modalities: Some(droidgear_core::minimax::MinimaxModalities {
                input: vec!["text".to_string()],
                output: vec!["text".to_string()],
                extra: Default::default(),
            }),
            reasoning: Some(true),
            thinking: Some(droidgear_core::minimax::MinimaxThinking {
                effort_options: vec!["off".to_string(), "high".to_string()],
                extra: Default::default(),
            }),
            tool_call: Some(true),
            headers: None,
            extra: Default::default(),
        },
    );
    droidgear_core::minimax::MinimaxProvider {
        name: Some("Acme".to_string()),
        kind: Some("custom".to_string()),
        enabled: Some(true),
        api: Some("openai-completions".to_string()),
        options: Some(droidgear_core::minimax::MinimaxProviderOptions {
            base_url: Some("https://api.acme.test/v1".to_string()),
            api_key: Some("sk-secret".to_string()),
            headers: None,
            extra: Default::default(),
        }),
        models,
        extra: Default::default(),
    }
}

#[test]
fn minimax_screens_are_in_minimax_nav_group() {
    let group =
        app::App::group_of_screen(app::Screen::Minimax).expect("Minimax should be a nav item");
    assert_eq!(app::App::nav_groups()[group].label, "MiniMax");
    for screen in [
        app::Screen::Minimax,
        app::Screen::MinimaxRuntime,
        app::Screen::MinimaxSessions,
        app::Screen::MinimaxCli,
    ] {
        assert_eq!(
            app::App::group_of_screen(screen),
            Some(group),
            "{screen:?} should live in the MiniMax group"
        );
    }
    assert!(app::App::nav_targets()
        .iter()
        .any(|(label, screen)| label == "minimax: providers" && *screen == app::Screen::Minimax));
    assert!(app::App::nav_targets()
        .iter()
        .any(|(label, screen)| label == "minimax: sessions"
            && *screen == app::Screen::MinimaxSessions));
}

#[test]
fn minimax_app_state_initializes_correctly() {
    let app = app::App::new(PathBuf::from("/tmp/test-home"));
    assert!(app.minimax_config.is_none());
    assert!(app.minimax_provider_ids.is_empty());
    assert_eq!(app.minimax_provider_index, 0);
    assert!(app.minimax_provider_id.is_none());
    assert!(app.minimax_provider_draft.is_none());
    assert_eq!(app.minimax_provider_field_index, 0);
    assert!(app.minimax_model_id.is_none());
    assert_eq!(app.minimax_model_field_index, 0);
    assert_eq!(app.minimax_runtime_field_index, 0);
    assert!(app.minimax_sessions.is_empty());
    assert_eq!(app.minimax_sessions_index, 0);
    assert!(app.minimax_cli_status.is_none());
}

#[test]
fn minimax_clamp_indices_does_not_panic_on_empty_state() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.clamp_indices();
    assert_eq!(app.minimax_provider_index, 0);
    assert_eq!(app.minimax_sessions_index, 0);
    assert_eq!(app.minimax_provider_field_index, 0);
    assert_eq!(app.minimax_model_field_index, 0);
    assert_eq!(app.minimax_runtime_field_index, 0);
}

#[test]
fn minimax_provider_list_keys_route_to_the_editor() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::Minimax;
    app.minimax_provider_ids = vec!["acme".to_string()];
    app.minimax_config = Some(droidgear_core::minimax::MinimaxConfig {
        config_path: "/tmp/config.yaml".to_string(),
        config_exists: true,
        providers: [("acme".to_string(), minimax_test_provider())]
            .into_iter()
            .collect(),
        runtime: Default::default(),
        managed_models: Vec::new(),
    });

    // "n" opens the new-provider prompt.
    super::keys_minimax::handle_minimax_key(&mut app, KeyCode::Char('n'));
    assert!(matches!(
        app.modal.as_ref(),
        Some(app::Modal::Input {
            action: app::InputAction::MinimaxCreateProvider,
            ..
        })
    ));
    app.modal = None;

    // "d" asks for confirmation before deleting.
    super::keys_minimax::handle_minimax_key(&mut app, KeyCode::Char('d'));
    assert!(matches!(
        app.modal.as_ref(),
        Some(app::Modal::Confirm {
            action: app::ConfirmAction::MinimaxDeleteProvider { provider_id },
            ..
        }) if provider_id == "acme"
    ));
    app.modal = None;

    // Enter opens the provider editor for the selected provider.
    super::keys_minimax::handle_minimax_key(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, app::Screen::MinimaxProvider);
    assert_eq!(app.minimax_provider_id.as_deref(), Some("acme"));
    assert!(app.minimax_provider_draft.is_some());
}

#[test]
fn minimax_provider_editor_fields_open_the_right_modal() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::MinimaxProvider;
    app.minimax_provider_id = Some("acme".to_string());
    app.minimax_provider_draft = Some(minimax_test_provider());

    app.minimax_provider_field_index = 0;
    super::keys_minimax::handle_minimax_provider_key(&mut app, KeyCode::Char('e'));
    match app.modal.take() {
        Some(app::Modal::Input {
            action: app::InputAction::MinimaxSetProviderName,
            value,
            ..
        }) => assert_eq!(value, "Acme"),
        other => panic!("expected the provider-name editor, got {other:?}"),
    }

    app.minimax_provider_field_index = 3;
    super::keys_minimax::handle_minimax_provider_key(&mut app, KeyCode::Char('e'));
    match app.modal.take() {
        Some(app::Modal::Select {
            options,
            action: app::SelectAction::MinimaxSetProviderApi { provider_id },
            ..
        }) => {
            assert_eq!(provider_id, "acme");
            assert!(options.contains(&"anthropic-messages".to_string()));
            assert!(options.contains(&"openai-completions".to_string()));
        }
        other => panic!("expected the api picker, got {other:?}"),
    }

    // The model entries start after the provider fields.
    app.minimax_provider_field_index = app::MINIMAX_PROVIDER_FIELD_COUNT;
    super::keys_minimax::handle_minimax_provider_key(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, app::Screen::MinimaxModel);
    assert_eq!(app.minimax_model_id.as_deref(), Some("model-a"));
}

#[test]
fn minimax_model_editor_opens_the_expected_field_editors() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::MinimaxModel;
    app.minimax_provider_id = Some("acme".to_string());
    app.minimax_provider_draft = Some(minimax_test_provider());
    app.minimax_model_id = Some("model-a".to_string());

    app.minimax_model_field_index = 3;
    super::keys_minimax::handle_minimax_model_key(&mut app, KeyCode::Char('e'));
    match app.modal.take() {
        Some(app::Modal::Input {
            action: app::InputAction::MinimaxSetModelContextLimit { model_id, .. },
            value,
            ..
        }) => {
            assert_eq!(model_id, "model-a");
            assert_eq!(value, "32000");
        }
        other => panic!("expected the context-limit editor, got {other:?}"),
    }

    app.minimax_model_field_index = 8;
    super::keys_minimax::handle_minimax_model_key(&mut app, KeyCode::Char('e'));
    match app.modal.take() {
        Some(app::Modal::Input {
            action: app::InputAction::MinimaxSetModelEffortOptions { model_id, .. },
            value,
            ..
        }) => {
            assert_eq!(model_id, "model-a");
            assert_eq!(value, "off, high");
        }
        other => panic!("expected the thinking-efforts editor, got {other:?}"),
    }
}

#[test]
fn minimax_sessions_screen_has_no_delete_key() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::MinimaxSessions;
    app.minimax_sessions = vec![droidgear_core::minimax_sessions::MinimaxSessionSummary {
        id: "s1".to_string(),
        title: "MiniMax session".to_string(),
        model: "MiniMax-M4".to_string(),
        created_at: 1_700_000_000_000.0,
        modified_at: 1_700_000_000_000.0,
        message_count: 3,
        token_usage: Default::default(),
        cost: 0.0,
        path: "/tmp/session-a".to_string(),
    }];

    // "d" must not open a delete confirmation: sessions are read-only.
    super::keys_minimax::handle_minimax_sessions_key(&mut app, KeyCode::Char('d'));
    assert!(app.modal.is_none());

    let action = super::keys_minimax::handle_minimax_sessions_key(&mut app, KeyCode::Enter);
    assert!(matches!(
        action,
        Some(super::Action::ViewMinimaxSession { path }) if path == "/tmp/session-a"
    ));
}

#[test]
fn minimax_runtime_screen_lists_the_runtime_scalars() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::MinimaxRuntime;
    app.minimax_config = Some(droidgear_core::minimax::MinimaxConfig {
        config_path: "/tmp/config.yaml".to_string(),
        config_exists: true,
        providers: Default::default(),
        runtime: droidgear_core::minimax::MinimaxRuntimeSettings {
            default_model: Some("minimax/MiniMax-M4".to_string()),
            default_model_variant: Some("fast".to_string()),
            permission_mode: Some("bypassPermissions".to_string()),
            minimax_model_source: Some("token_plan".to_string()),
        },
        managed_models: Vec::new(),
    });

    let rendered = render_visible(&app, 100, 24);
    for visible in [
        "defaultModel",
        "minimax/MiniMax-M4",
        "defaultModelVariant",
        "fast",
        "permissionMode",
        "bypassPermissions",
        "minimaxModelSource",
        "token_plan",
    ] {
        assert!(
            rendered.contains(visible),
            "Missing {visible} in:\n{rendered}"
        );
    }
}

#[test]
fn minimax_provider_screen_renders_the_provider_and_its_models() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::MinimaxProvider;
    app.minimax_provider_id = Some("acme".to_string());
    app.minimax_provider_draft = Some(minimax_test_provider());
    app.minimax_provider_field_index = app::MINIMAX_PROVIDER_FIELD_COUNT;

    let rendered = render_visible(&app, 100, 24);
    for visible in [
        "MiniMax Provider: acme",
        "Base URL",
        "https://api.acme.test/v1",
        "model-a",
        "Model A",
    ] {
        assert!(
            rendered.contains(visible),
            "Missing {visible} in:\n{rendered}"
        );
    }
    // The API key is never rendered in clear text.
    assert!(!rendered.contains("sk-secret"));
}

#[test]
fn minimax_provider_list_renders_provider_names_and_models() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::Minimax;
    app.minimax_provider_ids = vec!["acme".to_string()];
    app.minimax_config = Some(droidgear_core::minimax::MinimaxConfig {
        config_path: "/tmp/config.yaml".to_string(),
        config_exists: true,
        providers: [("acme".to_string(), minimax_test_provider())]
            .into_iter()
            .collect(),
        runtime: Default::default(),
        managed_models: Vec::new(),
    });

    let rendered = render_visible(&app, 100, 24);
    for visible in ["Acme", "[acme]", "openai-completions", "1 model(s)"] {
        assert!(
            rendered.contains(visible),
            "Missing {visible} in:\n{rendered}"
        );
    }
}

#[test]
fn minimax_cli_screen_shows_the_install_commands() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::MinimaxCli;
    app.minimax_cli_status = Some(droidgear_core::minimax_cli::MinimaxCliStatus {
        installed: false,
        program: None,
        version: None,
        error: Some("not found".to_string()),
    });

    let rendered = render_visible(&app, 120, 30);
    for visible in [
        "Launch mcode",
        "not installed",
        "Install commands:",
        "npm install -g @minimax-ai/code",
    ] {
        assert!(
            rendered.contains(visible),
            "Missing {visible} in:\n{rendered}"
        );
    }
}

#[test]
fn minimax_default_model_options_cover_managed_and_custom_models() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.minimax_config = Some(droidgear_core::minimax::MinimaxConfig {
        config_path: "/tmp/config.yaml".to_string(),
        config_exists: true,
        providers: [("acme".to_string(), minimax_test_provider())]
            .into_iter()
            .collect(),
        runtime: Default::default(),
        managed_models: vec![droidgear_core::minimax::MinimaxManagedModel {
            provider_id: "minimax".to_string(),
            model_id: "MiniMax-M4".to_string(),
            name: Some("M4".to_string()),
        }],
    });

    let options = super::keys_minimax::minimax_default_model_options(&app);
    assert!(options.contains(&"minimax/MiniMax-M4".to_string()));
    assert!(options.contains(&"custom_provider:acme/model-a".to_string()));
}

#[test]
fn minimax_provider_save_round_trips_through_the_config_file() {
    let temp = TempDir::new().unwrap();
    let data_dir = droidgear_core::minimax::get_minimax_home_for_home(temp.path()).unwrap();
    std::fs::create_dir_all(&data_dir).unwrap();
    write_file(
        &data_dir.join("config.yaml"),
        "# MiniMax Code configuration\nprovider:\n  minimax:\n    name: MiniMax\n",
    );

    let provider = minimax_test_provider();
    droidgear_core::minimax::save_minimax_provider_for_home(temp.path(), "acme", &provider)
        .unwrap();

    let config = droidgear_core::minimax::read_minimax_config_for_home(temp.path()).unwrap();
    let saved = config.providers.get("acme").expect("acme should be saved");
    assert_eq!(saved.api.as_deref(), Some("openai-completions"));
    assert_eq!(saved.models.len(), 1);
    assert_eq!(
        saved.models.get("model-a").unwrap().name.as_deref(),
        Some("Model A")
    );

    // The rest of the document survives the surgical write.
    let text = std::fs::read_to_string(data_dir.join("config.yaml")).unwrap();
    assert!(text.contains("# MiniMax Code configuration"));

    // Deleting removes the provider again.
    let removed =
        droidgear_core::minimax::delete_minimax_provider_for_home(temp.path(), "acme").unwrap();
    assert!(removed);
    let config = droidgear_core::minimax::read_minimax_config_for_home(temp.path()).unwrap();
    assert!(config.providers.is_empty());
}

#[test]
fn minimax_runtime_value_is_written_to_the_config_file() {
    let temp = TempDir::new().unwrap();
    let data_dir = droidgear_core::minimax::get_minimax_home_for_home(temp.path()).unwrap();
    std::fs::create_dir_all(&data_dir).unwrap();
    write_file(&data_dir.join("config.yaml"), "logLevel: info\n");

    droidgear_core::minimax::set_minimax_runtime_value_for_home(
        temp.path(),
        "permissionMode",
        Some("bypassPermissions"),
    )
    .unwrap();
    droidgear_core::minimax::set_minimax_runtime_value_for_home(
        temp.path(),
        "defaultModel",
        Some("acme/model-a"),
    )
    .unwrap();

    let config = droidgear_core::minimax::read_minimax_config_for_home(temp.path()).unwrap();
    assert_eq!(
        config.runtime.permission_mode.as_deref(),
        Some("bypassPermissions")
    );
    assert_eq!(
        config.runtime.default_model.as_deref(),
        Some("acme/model-a")
    );
    let text = std::fs::read_to_string(data_dir.join("config.yaml")).unwrap();
    assert!(text.contains("logLevel: info"));
}

#[test]
fn minimax_session_detail_shows_thinking_and_tool_calls() {
    let detail = droidgear_core::minimax_sessions::MinimaxSessionDetail {
        summary: droidgear_core::minimax_sessions::MinimaxSessionSummary {
            id: "s1".to_string(),
            title: "Session".to_string(),
            model: "MiniMax-M4".to_string(),
            created_at: 1_700_000_000_000.0,
            modified_at: 1_700_000_000_000.0,
            message_count: 1,
            token_usage: Default::default(),
            cost: 0.0,
            path: "/tmp/session-a".to_string(),
        },
        messages: vec![droidgear_core::minimax_sessions::MinimaxSessionMessage {
            id: "m1".to_string(),
            role: "assistant".to_string(),
            content: vec![
                droidgear_core::minimax_sessions::MinimaxSessionBlock {
                    content_type: "thinking".to_string(),
                    text: None,
                    thinking: Some("thinking about it".to_string()),
                    tool_name: None,
                    tool_call_id: None,
                    arguments_preview: None,
                    is_error: None,
                    truncated: false,
                },
                droidgear_core::minimax_sessions::MinimaxSessionBlock {
                    content_type: "toolCall".to_string(),
                    text: None,
                    thinking: None,
                    tool_name: Some("bash".to_string()),
                    tool_call_id: Some("call-1".to_string()),
                    arguments_preview: Some("{\"cmd\":\"ls\"}".to_string()),
                    is_error: None,
                    truncated: false,
                },
            ],
            timestamp: "2026-01-01T00:00:00Z".to_string(),
            tool_name: None,
            tool_call_id: None,
            is_error: None,
        }],
    };

    let text = super::actions::format_minimax_session_detail(&detail);
    assert!(text.contains("Title: Session"));
    assert!(text.contains("Model: MiniMax-M4"));
    assert!(text.contains("(thinking)"));
    assert!(text.contains("thinking about it"));
    assert!(text.contains("(tool: bash)"));
    assert!(text.contains("call-1"));
    assert!(text.contains("args: {\"cmd\":\"ls\"}"));
}

#[test]
fn minimax_test_report_shows_the_sanitized_endpoint_and_status() {
    let result = droidgear_core::minimax_test::MinimaxProviderTestResult {
        success: false,
        provider_id: "acme".to_string(),
        model_id: "model-a".to_string(),
        api: "openai-completions".to_string(),
        endpoint: "https://api.acme.test/v1/chat/completions".to_string(),
        http_status: Some(401),
        latency_ms: 42,
        response_text: None,
        matched_prompt: false,
        output_truncated: false,
        error: Some("HTTP 401: bad key".to_string()),
    };

    let report = super::actions::format_minimax_test_report(&result);
    assert!(report.contains("Endpoint: https://api.acme.test/v1/chat/completions"));
    assert!(report.contains("HTTP status: 401"));
    assert!(report.contains("Prompt matched: no"));
    assert!(report.contains("Output truncated: no"));
    assert!(report.contains("Error: HTTP 401: bad key"));

    let summary = super::actions::format_minimax_test_summary(&result);
    assert!(summary.contains("MiniMax FAILED acme/model-a"));
    assert!(summary.contains("HTTP 401"));
}

#[test]
fn minimax_channel_import_builds_and_saves_a_provider() {
    let temp = TempDir::new().unwrap();
    let data_dir = droidgear_core::minimax::get_minimax_home_for_home(temp.path()).unwrap();
    std::fs::create_dir_all(&data_dir).unwrap();
    write_file(&data_dir.join("config.yaml"), "logLevel: info\n");

    let mut app = app::App::new(temp.path().to_path_buf());
    app.minimax_import_pending_channel_id = Some("channel-1".to_string());
    app.minimax_import_pending_base_url = Some("https://api.acme.test".to_string());
    app.minimax_import_pending_api_key = Some("sk-imported".to_string());
    app.minimax_import_pending_models = Some(vec![droidgear_core::factory_settings::ModelInfo {
        id: "model-a".to_string(),
        name: Some("Model A".to_string()),
    }]);
    app.pending_multi_selected = Some(vec![true]);

    super::minimax_import::apply_minimax_channel_import(&mut app, None).unwrap();

    let config = droidgear_core::minimax::read_minimax_config_for_home(temp.path()).unwrap();
    let provider = config.providers.values().next().expect("one provider");
    assert_eq!(provider.api.as_deref(), Some("openai-completions"));
    assert_eq!(
        provider
            .options
            .as_ref()
            .and_then(|options| options.base_url.clone())
            .as_deref(),
        Some("https://api.acme.test/v1")
    );
    assert!(provider.models.contains_key("model-a"));
}

#[test]
fn minimax_model_key_m_sets_the_default_model() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::MinimaxModel;
    app.minimax_provider_id = Some("acme".to_string());
    app.minimax_provider_draft = Some(minimax_test_provider());
    app.minimax_model_id = Some("model-a".to_string());

    let action = super::keys_minimax::handle_minimax_model_key(&mut app, KeyCode::Char('m'));
    assert!(matches!(
        action,
        Some(super::Action::SetMinimaxDefaultModel { provider_id, model_id })
            if provider_id == "acme" && model_id == "model-a"
    ));
}

#[test]
fn minimax_default_model_action_writes_the_runtime_value() {
    let temp = TempDir::new().unwrap();
    let data_dir = droidgear_core::minimax::get_minimax_home_for_home(temp.path()).unwrap();
    std::fs::create_dir_all(&data_dir).unwrap();
    write_file(&data_dir.join("config.yaml"), "logLevel: info\n");

    let mut app = app::App::new(temp.path().to_path_buf());
    super::actions::run_action(
        &mut app,
        super::Action::SetMinimaxDefaultModel {
            provider_id: "acme".to_string(),
            model_id: "model-a".to_string(),
        },
    )
    .unwrap();

    let config = droidgear_core::minimax::read_minimax_config_for_home(temp.path()).unwrap();
    // Models of a custom provider carry the `custom_provider:` route prefix;
    // a bare provider/model is rejected by mcode at request time.
    assert_eq!(
        config.runtime.default_model.as_deref(),
        Some("custom_provider:acme/model-a")
    );
}

#[test]
fn minimax_epoch_formatter_renders_utc_timestamps() {
    // 2026-01-01T00:00:00Z in epoch milliseconds.
    assert_eq!(
        crate::ui::format_epoch_minutes(1_767_225_600_000.0),
        "2026-01-01 00:00"
    );
    assert_eq!(crate::ui::format_epoch_minutes(0.0), "-");
}

#[test]
fn nav_groups_cover_all_screens_exactly_once() {
    let screens = [
        app::Screen::Paths,
        app::Screen::DroidSettingsFiles,
        app::Screen::TrustedFolders,
        app::Screen::Factory,
        app::Screen::Mcp,
        app::Screen::ClaudeSettings,
        app::Screen::Codex,
        app::Screen::OpenCode,
        app::Screen::OpenClaw,
        app::Screen::Pi,
        app::Screen::Hermes,
        app::Screen::HermesSessions,
        app::Screen::Sessions,
        app::Screen::Specs,
        app::Screen::Channels,
        app::Screen::Missions,
        app::Screen::FactoryAuth,
        app::Screen::CodexAuth,
        app::Screen::OpenClawSubagents,
        app::Screen::OpenClawHelpers,
        app::Screen::DshDesktop,
        app::Screen::DshWeb,
        app::Screen::DshSessions,
        app::Screen::Minimax,
        app::Screen::MinimaxRuntime,
        app::Screen::MinimaxSessions,
        app::Screen::MinimaxCli,
        app::Screen::AntigravityConfig,
        app::Screen::AntigravityDesktop,
        app::Screen::AntigravityWorkspaces,
        app::Screen::AntigravityPermissions,
        app::Screen::AntigravityMcp,
        app::Screen::AntigravitySessions,
        app::Screen::AntigravityCli,
    ];
    for screen in screens {
        let group = app::App::group_of_screen(screen)
            .unwrap_or_else(|| panic!("{screen:?} should be a nav item"));
        let occurrences = app::App::nav_groups()[group]
            .items
            .iter()
            .filter(|(_, s)| *s == screen)
            .count();
        assert_eq!(occurrences, 1, "{screen:?} should appear exactly once");
    }
}

#[test]
fn nav_group_order_matches_gui_sidebar() {
    // The GUI tool switcher in LeftSideBar.tsx is authoritative; the TUI must
    // list harnesses in the same order.
    let labels: Vec<&str> = app::App::nav_groups()
        .iter()
        .filter(|group| !group.system)
        .map(|group| group.label)
        .collect();
    assert_eq!(
        labels,
        vec![
            "Droid",
            "OpenCode",
            "Codex",
            "Claude",
            "OpenClaw",
            "Hermes",
            "Pi",
            "OMP",
            "Copilot",
            "Dsh",
            "MiniMax",
            "Antigravity",
        ]
    );
}

#[test]
fn trusted_folders_state_initializes_and_is_navigable() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    assert!(app.trusted_folders.is_empty());
    assert_eq!(app.trusted_folders_index, 0);

    let group = app::App::group_of_screen(app::Screen::TrustedFolders)
        .expect("TrustedFolders should be a nav item");
    assert_eq!(app::App::nav_groups()[group].label, "Droid");

    app.screen = app::Screen::TrustedFolders;
    super::keys_trusted_folders::handle_trusted_folders_key(&mut app, KeyCode::Char('a'));
    assert!(matches!(
        app.modal.as_ref(),
        Some(app::Modal::Input {
            action: app::InputAction::TrustedFolderAdd,
            ..
        })
    ));
}

#[test]
fn trusted_folders_support_marking_and_select_all_for_batch_delete() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::TrustedFolders;
    app.trusted_folders = vec![
        droidgear_core::trusted_folders::TrustedFolder {
            path: "/tmp/a".to_string(),
            trusted_at: "a".to_string(),
        },
        droidgear_core::trusted_folders::TrustedFolder {
            path: "/tmp/b".to_string(),
            trusted_at: "b".to_string(),
        },
    ];

    super::keys_trusted_folders::handle_trusted_folders_key(&mut app, KeyCode::Char('A'));
    assert_eq!(app.trusted_folders_selected.len(), 2);
    super::keys_trusted_folders::handle_trusted_folders_key(&mut app, KeyCode::Char('d'));

    assert!(matches!(
        app.modal.as_ref(),
        Some(app::Modal::Confirm {
            action: app::ConfirmAction::TrustedFoldersDelete { paths },
            ..
        }) if paths == &vec!["/tmp/a".to_string(), "/tmp/b".to_string()]
    ));

    app.modal = None;
    super::keys_trusted_folders::handle_trusted_folders_key(&mut app, KeyCode::Char('A'));
    assert!(app.trusted_folders_selected.is_empty());
}

#[test]
fn go_back_from_multi_item_group_feature_returns_to_feature_list() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::Factory;
    app.go_back();
    assert_eq!(app.screen, app::Screen::FeatureList);
    assert_eq!(
        app.nav_index,
        app::App::group_of_screen(app::Screen::Factory).unwrap()
    );
}

#[test]
fn go_back_from_feature_list_returns_to_main() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::FeatureList;
    app.go_back();
    assert_eq!(app.screen, app::Screen::Main);
}

#[test]
fn go_back_from_single_item_group_returns_to_main() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::Channels;
    app.go_back();
    assert_eq!(app.screen, app::Screen::Main);
}

#[test]
fn go_back_from_sub_screen_returns_to_parent() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::McpServer;
    app.go_back();
    assert_eq!(app.screen, app::Screen::Mcp);
    app.go_back();
    assert_eq!(app.screen, app::Screen::FeatureList);
    app.go_back();
    assert_eq!(app.screen, app::Screen::Main);
}

#[test]
fn go_back_from_openclaw_helpers_returns_to_openclaw_feature_list() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::OpenClawHelpers;
    app.go_back();
    assert_eq!(app.screen, app::Screen::FeatureList);
    assert_eq!(
        app.nav_index,
        app::App::group_of_screen(app::Screen::OpenClawHelpers).unwrap()
    );
}

#[test]
fn main_enter_on_multi_item_group_opens_feature_list() {
    let home = TempDir::new().unwrap();
    let mut app = app::App::new(home.path().to_path_buf());
    app.nav_index = app::App::group_of_screen(app::Screen::Factory).unwrap();
    super::keys_main::handle_main_key(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, app::Screen::FeatureList);
    assert_eq!(app.feature_index, 0);
}

#[test]
fn main_enter_on_single_item_group_opens_screen_directly() {
    let home = TempDir::new().unwrap();
    let mut app = app::App::new(home.path().to_path_buf());
    app.nav_index = app::App::group_of_screen(app::Screen::Channels).unwrap();
    super::keys_main::handle_main_key(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, app::Screen::Channels);
}

#[test]
fn feature_list_enter_opens_selected_feature() {
    let home = TempDir::new().unwrap();
    let mut app = app::App::new(home.path().to_path_buf());
    app.screen = app::Screen::FeatureList;
    app.nav_index = app::App::group_of_screen(app::Screen::Factory).unwrap();
    app.feature_index = 3; // Auth Profiles
    super::keys_main::handle_feature_list_key(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, app::Screen::FactoryAuth);
}

#[test]
fn feature_list_escape_returns_to_main() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::FeatureList;
    super::keys_main::handle_feature_list_key(&mut app, KeyCode::Esc);
    assert_eq!(app.screen, app::Screen::Main);
}

#[test]
fn nav_targets_use_group_prefixed_labels() {
    let targets = app::App::nav_targets();
    assert!(targets
        .iter()
        .any(|(label, screen)| label == "droid: models" && *screen == app::Screen::Factory));
    assert!(targets.iter().any(|(label, screen)| {
        label == "codex: auth profiles" && *screen == app::Screen::CodexAuth
    }));
    assert!(targets
        .iter()
        .any(|(label, screen)| label == "channels" && *screen == app::Screen::Channels));
    // Labels must be unique so the picker can resolve by label.
    let mut labels: Vec<&String> = targets.iter().map(|(label, _)| label).collect();
    labels.sort();
    labels.dedup();
    assert_eq!(labels.len(), targets.len());
}

#[test]
fn nav_picker_filter_narrows_options_and_enter_resolves_by_label() {
    let home = TempDir::new().unwrap();
    let mut app = app::App::new(home.path().to_path_buf());
    super::keys_main::handle_main_key(&mut app, KeyCode::Char('s'));
    let Some(app::Modal::Select {
        options,
        index,
        action: app::SelectAction::GoToNav,
        ..
    }) = app.modal.clone()
    else {
        panic!("expected GoToNav select modal");
    };
    assert_eq!(options.len(), app::App::nav_targets().len());
    assert_eq!(index, 0);

    // Type "dro" to filter down to the Droid group's features.
    for c in ['d', 'r', 'o'] {
        super::keys_main::handle_key(&mut app, KeyCode::Char(c));
    }
    let Some(app::Modal::Select { options, .. }) = app.modal.clone() else {
        panic!("select modal should still be open");
    };
    assert_eq!(options.len(), 8);
    assert!(options.iter().all(|o| o.starts_with("droid:")));

    // Enter picks the first filtered option ("droid: models" -> Factory).
    super::keys_main::handle_key(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, app::Screen::Factory);
    assert!(app.modal.is_none());
    assert!(app.modal_filter.is_empty());
}

#[test]
fn droid_settings_link_key_opens_input_and_links_local_json_file() {
    let temp = TempDir::new().unwrap();
    write_file(&temp.path().join(".factory/settings.json"), "{}");
    let external = temp.path().join("team-settings.json");
    write_file(&external, r#"{"customModels":[]}"#);

    let mut app = app::App::new(temp.path().to_path_buf());
    app.screen = app::Screen::DroidSettingsFiles;

    super::keys_droid_settings::handle_droid_settings_files_key(&mut app, KeyCode::Char('i'));
    assert!(matches!(
        app.modal.as_ref(),
        Some(app::Modal::Input {
            action: app::InputAction::DroidSettingsLink,
            ..
        })
    ));

    modal::run_input_action(
        &mut app,
        app::InputAction::DroidSettingsLink,
        external.to_string_lossy().to_string(),
    )
    .unwrap();

    let files =
        droidgear_core::droid_settings_files::list_settings_files_for_home(temp.path()).unwrap();
    assert!(files
        .iter()
        .any(|f| f.is_external && f.is_active && f.name == "team-settings"));

    // The source file stays untouched at its original location.
    assert!(external.exists());
    assert_eq!(
        std::fs::read_to_string(&external).unwrap(),
        r#"{"customModels":[]}"#
    );
}

#[test]
fn baizhi_preset_routes_through_confirmation_and_roundtrips_symbolic_config() {
    let temp = TempDir::new().unwrap();
    let mut app = app::App::new(temp.path().to_path_buf());
    app.screen = app::Screen::Mcp;
    handle_key(&mut app, KeyCode::Char('b'));
    assert!(matches!(
        app.modal,
        Some(app::Modal::Confirm {
            action: app::ConfirmAction::McpAddBaizhi,
            ..
        })
    ));
    assert!(!temp.path().join(".factory/mcp.json").exists());
    handle_key(&mut app, KeyCode::Enter);
    assert!(app.modal.is_none());
    let loaded = droidgear_core::mcp::load_mcp_servers_for_home(temp.path()).unwrap();
    assert_eq!(loaded.len(), 1);
    let saved = &loaded[0];
    assert_eq!(saved.name, "baizhi");
    assert_eq!(
        saved.config.server_type,
        droidgear_core::mcp::McpServerType::Http
    );
    assert!(saved.config.disabled);
    assert_eq!(
        saved.config.url.as_deref(),
        Some("https://agent-toolkit.app.baizhi.cloud/mcp")
    );
    assert_eq!(
        saved
            .config
            .headers
            .as_ref()
            .unwrap()
            .get("Authorization")
            .map(String::as_str),
        Some("Bearer ${BAIZHI_API_KEY}")
    );
    assert!(saved.config.env.is_none());
    let disk: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(temp.path().join(".factory/mcp.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        disk["mcpServers"]["baizhi"],
        serde_json::json!({
            "type": "http", "disabled": true, "oauth": false,
            "url": "https://agent-toolkit.app.baizhi.cloud/mcp",
            "headers": { "Authorization": "Bearer ${BAIZHI_API_KEY}" }
        })
    );
}

#[test]
fn baizhi_preset_cancel_does_not_write_config() {
    let temp = TempDir::new().unwrap();
    let mut app = app::App::new(temp.path().to_path_buf());
    app.screen = app::Screen::Mcp;
    handle_key(&mut app, KeyCode::Char('b'));
    handle_key(&mut app, KeyCode::Esc);
    assert!(app.modal.is_none());
    assert!(!temp.path().join(".factory/mcp.json").exists());
}

#[test]
fn baizhi_preset_preserves_existing_entry_at_confirmation() {
    let temp = TempDir::new().unwrap();
    let mut app = app::App::new(temp.path().to_path_buf());
    app.screen = app::Screen::Mcp;
    handle_key(&mut app, KeyCode::Char('b'));
    let path = temp.path().join(".factory/mcp.json");
    let contents = "{\"mcpServers\":{\"baizhi\":{\"type\":\"http\",\"disabled\":false,\"url\":\"https://example.test/custom\",\"oauth\":{\"clientId\":\"synthetic-client\"}}}}";
    write_file(&path, contents);
    handle_key(&mut app, KeyCode::Enter);
    assert_eq!(std::fs::read_to_string(path).unwrap(), contents);
    assert!(app.toast_message().contains("already exists"));
}

#[test]
fn baizhi_confirmation_renders_endpoint_header_and_controls_at_80x24() {
    let temp = TempDir::new().unwrap();
    let mut app = app::App::new(temp.path().to_path_buf());
    app.screen = app::Screen::Mcp;
    handle_key(&mut app, KeyCode::Char('b'));
    let backend = ratatui::backend::TestBackend::new(80, 24);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| crate::ui::draw(frame, &app)).unwrap();
    let buffer = terminal.backend().buffer();
    let rendered = (0..24)
        .map(|y| (0..80).map(|x| buffer[(x, y)].symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    for visible in [
        "https://agent-toolkit.app.baizhi.cloud/mcp",
        "Authorization: Bearer ${BAIZHI_API_KEY}",
        "oauth:false",
        "y/Enter: yes  n/Esc: no",
    ] {
        assert!(
            rendered.contains(visible),
            "Missing {visible} in:\n{rendered}"
        );
    }
    assert!(!temp.path().join(".factory/mcp.json").exists());
}

// --- DSH configuration screen (AGENTS.md rule 9) ---

fn dsh_config_write_profile(home: &Path, patch: &str) {
    let dir = home.join(".dsh/profiles/desktop");
    std::fs::create_dir_all(&dir).unwrap();
    write_file(
        &dir.join("package.json"),
        r#"{"name":"dsh-profile-desktop","private":true,"dsh":{"profile":{"bundles":["droidgear-test-bundle"]}}}"#,
    );
    write_file(&dir.join("cordis.yml"), "[]\n");
    write_file(&dir.join("cordis.patch.yml"), patch);
}

fn wait_dsh_config(app: &mut app::App) {
    for _ in 0..400 {
        super::refresh::poll_dsh_config_refresh(app);
        if !app.dsh_config_loading {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!(
        "DSH configuration refresh did not finish (toast: {})",
        app.toast_message()
    );
}

fn dsh_config_entry(
    id: &str,
    tier: &str,
    layer: &str,
) -> droidgear_core::dsh_config::DshConfigEntryView {
    droidgear_core::dsh_config::DshConfigEntryView {
        id: id.to_string(),
        package_name: format!("@deepseek-ai/dsh-{id}"),
        layer: layer.to_string(),
        tier: tier.to_string(),
        description: String::new(),
        disabled: false,
        has_js: false,
        config: None,
        overridden: false,
        shadowed_by_home: false,
        fields: Vec::new(),
    }
}

fn dsh_config_field(
    name: &str,
    kind: &str,
    value: serde_json::Value,
    default: serde_json::Value,
) -> droidgear_core::dsh_config::DshConfigFieldView {
    droidgear_core::dsh_config::DshConfigFieldView {
        name: name.to_string(),
        kind: kind.to_string(),
        value: Some(value),
        default: Some(default),
        enum_values: vec!["light".to_string(), "dark".to_string()],
        volatile: true,
        secret: false,
        description: String::new(),
        overridden: true,
        tier: "A".to_string(),
    }
}

fn dsh_config_warning(
    severity: &str,
    code: &str,
    message: &str,
    hint: &str,
) -> droidgear_core::dsh_config::DshMigrationWarning {
    droidgear_core::dsh_config::DshMigrationWarning {
        code: code.to_string(),
        severity: severity.to_string(),
        entry_id: None,
        message: message.to_string(),
        hint: hint.to_string(),
    }
}

fn dsh_config_snapshot(
    entries: Vec<droidgear_core::dsh_config::DshConfigEntryView>,
    warnings: Vec<droidgear_core::dsh_config::DshMigrationWarning>,
) -> droidgear_core::dsh_config::DshConfigSnapshot {
    droidgear_core::dsh_config::DshConfigSnapshot {
        schema_version: "0.4.0-rc.1".to_string(),
        installed_version: Some("0.4.0-rc.1".to_string()),
        profile: Some("desktop".to_string()),
        profile_patch_path: "/tmp/home/.dsh/profiles/desktop/cordis.patch.yml".to_string(),
        home_patch_path: "/tmp/home/.dsh/cordis.patch.yml".to_string(),
        home_patch_exists: false,
        legacy_settings_path: "/tmp/home/.dsh/settings.yaml".to_string(),
        legacy_settings_exists: false,
        patch_hash: "0123456789abcdef".to_string(),
        entries,
        warnings,
    }
}

fn render_visible(app: &app::App, width: u16, height: u16) -> String {
    let backend = ratatui::backend::TestBackend::new(width, height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(|frame| crate::ui::draw(frame, app)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn dsh_config_screen_initializes_correctly() {
    let app = app::App::new(PathBuf::from("/tmp/test-home"));
    assert!(app.dsh_config_snapshot.is_none());
    assert_eq!(app.dsh_config_index, 0);
    assert!(app.dsh_config_expanded.is_empty());
    assert_eq!(app.dsh_config_focus, app::DshConfigFocus::Entries);
    assert_eq!(app.dsh_config_field_index, 0);
    assert!(!app.dsh_config_loading);
    assert!(app.dsh_config_ordered_entries().is_empty());
    let _screen = app::Screen::DshConfig;
}

#[test]
fn dsh_c_key_opens_config_screen_from_dsh_list() {
    let temp = TempDir::new().unwrap();
    let mut app = app::App::new(temp.path().to_path_buf());
    app.screen = app::Screen::DshDesktop;

    super::keys_dsh::handle_dsh_key(&mut app, KeyCode::Char('c'));

    assert_eq!(app.screen, app::Screen::DshConfig);
    assert!(app.dsh_config_loading);
    wait_dsh_config(&mut app);
    assert!(!app.dsh_config_loading);
    // No ~/.dsh/profiles in this home: the snapshot explains that instead of
    // silently showing an empty list.
    let snapshot = app.dsh_config_snapshot.as_ref().expect("snapshot");
    assert!(snapshot.profile.is_none());
    assert!(snapshot
        .warnings
        .iter()
        .any(|warning| warning.code == "DSH_CONFIG_NO_PROFILE" && warning.severity == "error"));
    assert!(snapshot.entries.is_empty());
}

#[test]
fn dsh_config_empty_profile_renders_error_warning_and_no_entries() {
    let temp = TempDir::new().unwrap();
    let mut app = app::App::new(temp.path().to_path_buf());
    app.screen = app::Screen::DshConfig;
    super::refresh::request_dsh_config_refresh(&mut app);
    wait_dsh_config(&mut app);

    let rendered = render_visible(&app, 100, 30);
    for visible in [
        "Dsh Config",
        "Profile: (none)",
        "[E]",
        "No DSH runtime profile",
        "Entries (0)",
        "No configuration entries",
    ] {
        assert!(
            rendered.contains(visible),
            "Missing {visible} in:\n{rendered}"
        );
    }
}

#[test]
fn dsh_config_renders_header_tiered_entries_and_warnings() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::DshConfig;

    let mut theme = dsh_config_entry("ui-theme", "A", "profile");
    theme.overridden = true;
    theme.has_js = true;
    theme.fields = vec![
        {
            let mut field = dsh_config_field(
                "preference",
                "enum",
                serde_json::json!("dark"),
                serde_json::json!("system"),
            );
            field.enum_values = vec!["light".to_string(), "dark".to_string()];
            field
        },
        dsh_config_field(
            "fontSize",
            "number",
            serde_json::json!(14),
            serde_json::json!(13),
        ),
        {
            let mut field = dsh_config_field(
                "textFontFamily",
                "string",
                serde_json::json!("Inter"),
                serde_json::json!(""),
            );
            field.secret = true;
            field
        },
    ];
    let mut log = dsh_config_entry("session-log-deepseek", "B", "bundle:@deepseek-ai/dsh-base");
    log.disabled = true;
    let mut search = dsh_config_entry("web-search-deepseek", "B", "home");
    search.shadowed_by_home = true;
    app.dsh_config_snapshot = Some(dsh_config_snapshot(
        vec![search, theme, log],
        vec![
            dsh_config_warning("error", "ERR", "tools.mode is invalid", "Use native or ptc"),
            dsh_config_warning("warning", "WARN", "field was removed", "Remove the field"),
            dsh_config_warning(
                "info",
                "INFO",
                "legacy settings present",
                "No action needed",
            ),
        ],
    ));
    app.dsh_config_expanded.insert("ui-theme".to_string());
    app.dsh_config_index = 0; // first entry in display order is tier A: ui-theme

    let rendered = render_visible(&app, 120, 40);

    for visible in [
        "Dsh Config",
        "Profile: desktop",
        "Schema: 0.4.0-rc.1",
        "Installed: 0.4.0-rc.1",
        "Profile patch: /tmp/home/.dsh/profiles/desktop/cordis.patch.yml",
        "Patch hash: 0123456789abcdef",
        "Warnings (3)",
        "[E]",
        "[W]",
        "[i]",
        "tools.mode is invalid",
        "Use native or ptc",
        "legacy settings present",
        "-- tier A --",
        "-- tier B --",
        "ui-theme",
        "session-log-deepseek",
        "web-search-deepseek",
        "[disabled]",
        "[override]",
        "[home]",
        "[js]",
        "preference",
        "fontSize",
        "textFontFamily",
        "<secret>",
        "[volatile]",
        "[secret]",
        "default:",
        "Entries (3)",
    ] {
        assert!(
            rendered.contains(visible),
            "Missing {visible} in:\n{rendered}"
        );
    }

    // Tiers are grouped in order A before B, and the flag-only home entry
    // stays out of the writable profile layer.
    let tier_a = rendered.find("-- tier A --").expect("tier A header");
    let tier_b = rendered.find("-- tier B --").expect("tier B header");
    let first_entry = rendered.find("ui-theme").expect("ui-theme");
    assert!(tier_a < first_entry && first_entry < tier_b);
}

#[test]
fn dsh_config_renders_no_warnings_state() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::DshConfig;
    app.dsh_config_snapshot = Some(dsh_config_snapshot(Vec::new(), Vec::new()));

    let rendered = render_visible(&app, 100, 30);
    assert!(rendered.contains("Warnings (0)"), "{rendered}");
    assert!(rendered.contains("No warnings"), "{rendered}");
}

#[test]
fn dsh_config_navigation_expands_entries_and_moves_fields() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::DshConfig;

    let mut first = dsh_config_entry("alpha", "A", "profile");
    first.fields = vec![
        dsh_config_field("one", "number", serde_json::json!(1), serde_json::json!(1)),
        dsh_config_field(
            "two",
            "boolean",
            serde_json::json!(true),
            serde_json::json!(true),
        ),
    ];
    let second = dsh_config_entry("beta", "A", "profile");
    let third = dsh_config_entry("gamma", "C", "bundle:@deepseek-ai/dsh-base");
    app.dsh_config_snapshot = Some(dsh_config_snapshot(vec![first, second, third], Vec::new()));

    let press = |app: &mut app::App, code: KeyCode| {
        super::keys_dsh_config::handle_dsh_config_key(app, code);
    };

    press(&mut app, KeyCode::Down);
    assert_eq!(app.dsh_config_index, 1);
    press(&mut app, KeyCode::PageDown);
    assert_eq!(app.dsh_config_index, 2);
    press(&mut app, KeyCode::Down);
    assert_eq!(app.dsh_config_index, 2, "clamped at the last entry");
    press(&mut app, KeyCode::Up);
    assert_eq!(app.dsh_config_index, 1);
    press(&mut app, KeyCode::PageUp);
    assert_eq!(app.dsh_config_index, 0);

    // Enter toggles the field list, Tab moves focus into it.
    press(&mut app, KeyCode::Enter);
    assert!(app.dsh_config_expanded.contains("alpha"));
    assert_eq!(app.dsh_config_focus, app::DshConfigFocus::Entries);
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.dsh_config_focus, app::DshConfigFocus::Fields);
    press(&mut app, KeyCode::Down);
    assert_eq!(app.dsh_config_field_index, 1);
    press(&mut app, KeyCode::Down);
    assert_eq!(app.dsh_config_field_index, 1, "clamped at the last field");
    press(&mut app, KeyCode::PageUp);
    assert_eq!(app.dsh_config_field_index, 0);
    press(&mut app, KeyCode::Tab);
    assert_eq!(app.dsh_config_focus, app::DshConfigFocus::Entries);
    press(&mut app, KeyCode::Enter);
    assert!(!app.dsh_config_expanded.contains("alpha"));
}

#[test]
fn dsh_config_d_toggles_disabled_through_core() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(
        temp.path(),
        "- id: session-log-deepseek\n  name: '@deepseek-ai/dsh-session-log-deepseek'\n  config:\n    enabled: true\n",
    );
    let mut app = app::App::new(temp.path().to_path_buf());
    app.dsh_active_profile = Some("desktop".to_string());
    app.screen = app::Screen::DshConfig;
    super::refresh::request_dsh_config_refresh(&mut app);
    wait_dsh_config(&mut app);

    let snapshot = app
        .dsh_config_snapshot
        .as_ref()
        .unwrap_or_else(|| panic!("snapshot missing; toast={}", app.toast_message()));
    assert_eq!(snapshot.entries.len(), 1);
    assert_eq!(snapshot.entries[0].id, "session-log-deepseek");
    assert!(!snapshot.entries[0].disabled);

    super::keys_dsh_config::handle_dsh_config_key(&mut app, KeyCode::Char('d'));
    assert!(
        app.toast_message().contains("Disabled"),
        "{}",
        app.toast_message()
    );
    wait_dsh_config(&mut app);

    let patch = std::fs::read_to_string(temp.path().join(".dsh/profiles/desktop/cordis.patch.yml"))
        .unwrap();
    assert!(patch.contains("disabled: true"), "{patch}");
    let snapshot = app.dsh_config_snapshot.as_ref().expect("snapshot");
    assert!(snapshot.entries[0].disabled);

    super::keys_dsh_config::handle_dsh_config_key(&mut app, KeyCode::Char('d'));
    wait_dsh_config(&mut app);
    assert!(!app.dsh_config_snapshot.as_ref().unwrap().entries[0].disabled);
}

#[test]
fn dsh_config_edits_boolean_field_through_select_modal() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(
        temp.path(),
        "- id: session-log-deepseek\n  name: '@deepseek-ai/dsh-session-log-deepseek'\n  config:\n    enabled: true\n",
    );
    let mut app = app::App::new(temp.path().to_path_buf());
    app.dsh_active_profile = Some("desktop".to_string());
    app.screen = app::Screen::DshConfig;
    super::refresh::request_dsh_config_refresh(&mut app);
    wait_dsh_config(&mut app);

    super::keys_dsh_config::handle_dsh_config_key(&mut app, KeyCode::Enter);
    assert!(app.dsh_config_expanded.contains("session-log-deepseek"));
    super::keys_dsh_config::handle_dsh_config_key(&mut app, KeyCode::Tab);
    assert_eq!(app.dsh_config_focus, app::DshConfigFocus::Fields);

    // The first schema field is the `enabled` boolean.
    super::keys_dsh_config::handle_dsh_config_key(&mut app, KeyCode::Enter);
    let Some(app::Modal::Select {
        options,
        index,
        action,
        ..
    }) = app.modal.take()
    else {
        panic!("expected a select modal, got {:?}", app.modal);
    };
    assert_eq!(options, vec!["true".to_string(), "false".to_string()]);
    assert_eq!(index, 0);

    modal::run_select_action(&mut app, action, 1, Some("false".to_string())).unwrap();
    wait_dsh_config(&mut app);

    let patch = std::fs::read_to_string(temp.path().join(".dsh/profiles/desktop/cordis.patch.yml"))
        .unwrap();
    assert!(patch.contains("enabled: false"), "{patch}");
    let snapshot = app.dsh_config_snapshot.as_ref().expect("snapshot");
    assert_eq!(
        snapshot.entries[0].config,
        Some(serde_json::json!({"enabled": false}))
    );
    assert!(
        app.toast_message().contains("Saved"),
        "{}",
        app.toast_message()
    );
}

// --- DSH provider default reasoning + agent default model (task-10) ---

fn dsh_provider_with_models() -> droidgear_core::dsh::DshProviderConfig {
    droidgear_core::dsh::DshProviderConfig {
        base_url: Some("https://example.com/v1".to_string()),
        api_key_env: Some("TEST_API_KEY".to_string()),
        ..Default::default()
    }
}

fn dsh_provider_app(home: &Path) -> app::App {
    let mut app = app::App::new(home.to_path_buf());
    app.dsh_active_profile = Some("desktop".to_string());
    app.screen = app::Screen::DshProvider;
    app.dsh_provider_id = Some("test-provider".to_string());
    super::refresh::refresh_dsh(&mut app);
    app.dsh_provider_field_index = 6;
    app
}

#[test]
fn dsh_provider_reasoning_field_edit_persists_and_clears() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(temp.path(), "[]\n");
    droidgear_core::dsh::save_dsh_provider_for_profile(
        temp.path(),
        Some("desktop"),
        "test-provider",
        &dsh_provider_with_models(),
    )
    .unwrap();

    let mut app = dsh_provider_app(temp.path());
    super::keys_dsh::handle_dsh_provider_key(&mut app, KeyCode::Enter);
    let Some(app::Modal::Input { action, value, .. }) = app.modal.take() else {
        panic!("expected reasoning input, got {:?}", app.modal);
    };
    assert!(value.is_empty());
    super::modal::run_input_action(&mut app, action, "HIGH".to_string()).unwrap();

    let patch = std::fs::read_to_string(temp.path().join(".dsh/profiles/desktop/cordis.patch.yml"))
        .unwrap();
    assert!(patch.contains("reasoning: high"), "{patch}");
    let current =
        droidgear_core::dsh::read_dsh_current_config_for_profile(temp.path(), Some("desktop"))
            .unwrap();
    assert_eq!(
        current
            .providers
            .get("test-provider")
            .unwrap()
            .reasoning
            .as_deref(),
        Some("high")
    );

    let rendered = render_visible(&app, 100, 30);
    assert!(rendered.contains("Default Reasoning"), "{rendered}");
    assert!(rendered.contains("high"), "{rendered}");

    // An empty submission clears the route default again.
    app.dsh_provider_field_index = 6;
    super::keys_dsh::handle_dsh_provider_key(&mut app, KeyCode::Enter);
    let Some(app::Modal::Input { action, value, .. }) = app.modal.take() else {
        panic!("expected reasoning input, got {:?}", app.modal);
    };
    assert_eq!(value, "high");
    super::modal::run_input_action(&mut app, action, String::new()).unwrap();
    let current =
        droidgear_core::dsh::read_dsh_current_config_for_profile(temp.path(), Some("desktop"))
            .unwrap();
    assert!(current
        .providers
        .get("test-provider")
        .unwrap()
        .reasoning
        .is_none());
}

#[test]
fn dsh_provider_reasoning_invalid_value_keeps_dialog_and_does_not_write() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(temp.path(), "[]\n");
    droidgear_core::dsh::save_dsh_provider_for_profile(
        temp.path(),
        Some("desktop"),
        "test-provider",
        &dsh_provider_with_models(),
    )
    .unwrap();
    let mut app = dsh_provider_app(temp.path());

    app.modal = Some(app::Modal::Input {
        title: "Default reasoning".to_string(),
        value: "turbo".to_string(),
        cursor: usize::MAX,
        is_secret: false,
        action: app::InputAction::DshSetProviderReasoning {
            provider_id: "test-provider".to_string(),
        },
    });
    handle_key(&mut app, KeyCode::Enter);

    assert!(
        matches!(app.modal, Some(app::Modal::Input { .. })),
        "invalid value must keep the dialog open"
    );
    match app.modal.as_ref() {
        Some(app::Modal::Input { value, .. }) => assert_eq!(value, "turbo"),
        other => panic!("expected input dialog, got {other:?}"),
    }
    assert!(
        app.toast_message().contains("Invalid reasoning level"),
        "{}",
        app.toast_message()
    );
    let rendered = render_visible(&app, 110, 30);
    assert!(rendered.contains("Invalid reasoning level"), "{rendered}");

    let current =
        droidgear_core::dsh::read_dsh_current_config_for_profile(temp.path(), Some("desktop"))
            .unwrap();
    assert!(current
        .providers
        .get("test-provider")
        .unwrap()
        .reasoning
        .is_none());
}

#[test]
fn dsh_model_g_writes_agent_default_model() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(
        temp.path(),
        "- id: agent-default-model\n  name: '@deepseek-ai/dsh-agent-default-model'\n  config:\n    provider: old-provider\n    model: old-model\n",
    );
    let mut provider = dsh_provider_with_models();
    provider.reasoning = Some("high".to_string());
    provider.models = vec![droidgear_core::dsh::DshModel {
        id: "test-model".to_string(),
        ..Default::default()
    }];
    droidgear_core::dsh::save_dsh_provider_for_profile(
        temp.path(),
        Some("desktop"),
        "test-provider",
        &provider,
    )
    .unwrap();

    let mut app = app::App::new(temp.path().to_path_buf());
    app.dsh_active_profile = Some("desktop".to_string());
    app.screen = app::Screen::DshModel;
    app.dsh_provider_id = Some("test-provider".to_string());
    app.dsh_model_index = 0;
    app.dsh_model_field_index = 0;
    super::refresh::refresh_dsh(&mut app);

    super::keys_dsh::handle_dsh_model_key(&mut app, KeyCode::Char('g'));
    assert!(
        app.toast_message().contains("Default model"),
        "{}",
        app.toast_message()
    );

    let snapshot = droidgear_core::dsh_config::read_dsh_config_snapshot_for_home(
        temp.path(),
        Some("desktop".to_string()),
    )
    .unwrap();
    let entry = snapshot
        .entries
        .iter()
        .find(|entry| entry.id == "agent-default-model")
        .expect("agent-default-model entry");
    assert_eq!(
        entry.config,
        Some(serde_json::json!({
            "provider": "test-provider",
            "model": "test-model",
            "reasoningEffort": "high",
        }))
    );
    let patch = std::fs::read_to_string(temp.path().join(".dsh/profiles/desktop/cordis.patch.yml"))
        .unwrap();
    assert!(patch.contains("reasoningEffort: high"), "{patch}");

    // The model screen advertises the shortcut and flags the current default.
    app.dsh_config_snapshot = Some(snapshot);
    let rendered = render_visible(&app, 110, 30);
    assert!(rendered.contains("g: set default model"), "{rendered}");
    assert!(rendered.contains("current default"), "{rendered}");

    // Without a provider-level reasoning default the entry omits it.
    provider.reasoning = None;
    droidgear_core::dsh::save_dsh_provider_for_profile(
        temp.path(),
        Some("desktop"),
        "test-provider",
        &provider,
    )
    .unwrap();
    super::refresh::refresh_dsh(&mut app);
    super::keys_dsh::handle_dsh_model_key(&mut app, KeyCode::Char('g'));
    let snapshot = droidgear_core::dsh_config::read_dsh_config_snapshot_for_home(
        temp.path(),
        Some("desktop".to_string()),
    )
    .unwrap();
    let entry = snapshot
        .entries
        .iter()
        .find(|entry| entry.id == "agent-default-model")
        .expect("agent-default-model entry");
    assert_eq!(
        entry.config,
        Some(serde_json::json!({
            "provider": "test-provider",
            "model": "test-model",
        }))
    );
}

// --- DSH model input modalities (task-12) ---

fn dsh_model_app(home: &Path) -> app::App {
    let mut provider = dsh_provider_with_models();
    provider.models = vec![droidgear_core::dsh::DshModel {
        id: "test-model".to_string(),
        ..Default::default()
    }];
    droidgear_core::dsh::save_dsh_provider_for_profile(
        home,
        Some("desktop"),
        "test-provider",
        &provider,
    )
    .unwrap();
    let mut app = app::App::new(home.to_path_buf());
    app.dsh_active_profile = Some("desktop".to_string());
    app.screen = app::Screen::DshModel;
    app.dsh_provider_id = Some("test-provider".to_string());
    app.dsh_model_index = 0;
    app.dsh_model_field_index = 5;
    super::refresh::refresh_dsh(&mut app);
    app
}

fn dsh_model_input(home: &Path) -> Option<Vec<String>> {
    let config =
        droidgear_core::dsh::read_dsh_current_config_for_profile(home, Some("desktop")).unwrap();
    config
        .providers
        .get("test-provider")
        .unwrap()
        .models
        .first()
        .unwrap()
        .input
        .clone()
}

fn select_model_input(app: &mut app::App) -> (app::SelectAction, usize) {
    super::keys_dsh::handle_dsh_model_key(app, KeyCode::Enter);
    let Some(app::Modal::Select { action, index, .. }) = app.modal.take() else {
        panic!("expected input modality select, got {:?}", app.modal);
    };
    (action, index)
}

#[test]
fn dsh_model_input_field_selects_text_image_and_auto() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(temp.path(), "[]\n");
    let mut app = dsh_model_app(temp.path());

    let (action, index) = select_model_input(&mut app);
    assert_eq!(index, 2, "unset input shows the auto option");
    super::modal::run_select_action(&mut app, action, 1, Some("text+image".to_string())).unwrap();
    assert_eq!(
        dsh_model_input(temp.path()),
        Some(vec!["text".to_string(), "image".to_string()])
    );
    let patch = std::fs::read_to_string(temp.path().join(".dsh/profiles/desktop/cordis.patch.yml"))
        .unwrap();
    assert!(patch.contains("input:"), "{patch}");
    assert!(patch.contains("- image"), "{patch}");

    super::refresh::refresh_dsh(&mut app);
    let rendered = render_visible(&app, 110, 30);
    assert!(rendered.contains("Input"), "{rendered}");
    assert!(rendered.contains("text, image"), "{rendered}");
    assert!(
        rendered.contains("Input field: text / text+image"),
        "{rendered}"
    );

    // The saved value is preselected next time round.
    let (action, index) = select_model_input(&mut app);
    assert_eq!(index, 1);
    super::modal::run_select_action(&mut app, action, 0, Some("text".to_string())).unwrap();
    assert_eq!(dsh_model_input(temp.path()), Some(vec!["text".to_string()]));

    // Auto clears the explicit list again.
    let (action, _) = select_model_input(&mut app);
    super::modal::run_select_action(&mut app, action, 2, Some("(auto: registry)".to_string()))
        .unwrap();
    assert_eq!(dsh_model_input(temp.path()), None);
    let patch = std::fs::read_to_string(temp.path().join(".dsh/profiles/desktop/cordis.patch.yml"))
        .unwrap();
    assert!(!patch.contains("input:"), "{patch}");
}

#[test]
fn dsh_model_input_cancel_does_not_write() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(temp.path(), "[]\n");
    let mut app = dsh_model_app(temp.path());
    let (action, _) = select_model_input(&mut app);
    // Esc/cancel arrives as `selected == None`.
    super::modal::run_select_action(&mut app, action, 0, None).unwrap();
    assert_eq!(dsh_model_input(temp.path()), None);
}

// --- DSH provider apiKeyEnv auto-derivation (task-14) ---

fn dsh_provider_create_app(home: &Path) -> app::App {
    let mut app = app::App::new(home.to_path_buf());
    app.dsh_active_profile = Some("desktop".to_string());
    app.screen = app::Screen::DshDesktop;
    super::refresh::refresh_dsh(&mut app);
    app
}

fn dsh_patch_text(home: &Path) -> String {
    std::fs::read_to_string(home.join(".dsh/profiles/desktop/cordis.patch.yml")).unwrap()
}

fn dsh_provider_env(home: &Path, provider_id: &str) -> Option<String> {
    let config =
        droidgear_core::dsh::read_dsh_current_config_for_profile(home, Some("desktop")).unwrap();
    config
        .providers
        .get(provider_id)
        .unwrap()
        .api_key_env
        .clone()
}

#[test]
fn dsh_provider_save_derives_api_key_env_when_empty() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(temp.path(), "[]\n");
    let mut app = dsh_provider_create_app(temp.path());

    super::modal::run_input_action(
        &mut app,
        app::InputAction::DshAddProvider,
        "openrouter".to_string(),
    )
    .unwrap();
    assert!(
        dsh_patch_text(temp.path()).contains("apiKeyEnv: OPENROUTER_API_KEY"),
        "{}",
        dsh_patch_text(temp.path())
    );
    assert_eq!(
        dsh_provider_env(temp.path(), "openrouter").as_deref(),
        Some("OPENROUTER_API_KEY")
    );

    // Clearing the field keeps the derived reference instead of writing None.
    super::modal::run_input_action(
        &mut app,
        app::InputAction::DshSetProviderApiKeyEnv {
            provider_id: "openrouter".to_string(),
        },
        String::new(),
    )
    .unwrap();
    assert_eq!(
        dsh_provider_env(temp.path(), "openrouter").as_deref(),
        Some("OPENROUTER_API_KEY")
    );
}

#[test]
fn dsh_provider_explicit_api_key_env_is_preserved() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(temp.path(), "[]\n");
    let mut envless = dsh_provider_with_models();
    envless.api_key_env = None;
    droidgear_core::dsh::save_dsh_provider_for_profile(
        temp.path(),
        Some("desktop"),
        "test-provider",
        &envless,
    )
    .unwrap();

    let mut app = dsh_provider_create_app(temp.path());
    super::modal::run_input_action(
        &mut app,
        app::InputAction::DshSetProviderApiKeyEnv {
            provider_id: "test-provider".to_string(),
        },
        "MY_KEY".to_string(),
    )
    .unwrap();

    assert!(
        dsh_patch_text(temp.path()).contains("apiKeyEnv: MY_KEY"),
        "{}",
        dsh_patch_text(temp.path())
    );
    assert_eq!(
        dsh_provider_env(temp.path(), "test-provider").as_deref(),
        Some("MY_KEY")
    );
}

#[test]
fn dsh_provider_derived_api_key_env_sanitizes_hyphens() {
    assert_eq!(
        super::keys_dsh::dsh_default_api_key_env("my-route"),
        "MY_ROUTE_API_KEY"
    );
    assert_eq!(
        super::keys_dsh::dsh_default_api_key_env("302ai"),
        "_302AI_API_KEY"
    );
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(temp.path(), "[]\n");
    let mut app = dsh_provider_create_app(temp.path());
    super::modal::run_input_action(
        &mut app,
        app::InputAction::DshAddProvider,
        "my-route-2".to_string(),
    )
    .unwrap();
    assert_eq!(
        dsh_provider_env(temp.path(), "my-route-2").as_deref(),
        Some("MY_ROUTE_2_API_KEY")
    );
    assert!(dsh_patch_text(temp.path()).contains("apiKeyEnv: MY_ROUTE_2_API_KEY"));
}

#[test]
fn dsh_config_auxiliary_model_fields_select_keywords_routes_and_effort() {
    let temp = TempDir::new().unwrap();
    let dir = temp.path().join(".dsh/profiles/desktop");
    std::fs::create_dir_all(&dir).unwrap();
    write_file(
        &dir.join("package.json"),
        r#"{"name":"dsh-profile-desktop","private":true,"dsh":{"profile":{"bundles":["@deepseek-ai/dsh-base","@deepseek-ai/dsh-web-app"]}}}"#,
    );
    write_file(&dir.join("cordis.yml"), "[]\n");
    write_file(&dir.join("cordis.patch.yml"), "[]\n");
    let mut app = app::App::new(temp.path().to_path_buf());
    app.dsh_active_profile = Some("desktop".to_string());
    app.screen = app::Screen::DshConfig;
    super::refresh::request_dsh_config_refresh(&mut app);
    wait_dsh_config(&mut app);

    let ordered = app.dsh_config_ordered_entries();
    let title_index = ordered
        .iter()
        .position(|entry| entry.id == "auxiliary-model-session-title")
        .expect("auxiliary-model-session-title in snapshot");
    app.dsh_config_index = title_index;
    app.dsh_config_expanded
        .insert("auxiliary-model-session-title".to_string());
    app.dsh_config_focus = app::DshConfigFocus::Fields;
    app.dsh_config_field_index = 0; // model

    super::keys_dsh_config::handle_dsh_config_key(&mut app, KeyCode::Enter);
    let (action, options) = match app.modal.take() {
        Some(app::Modal::Select {
            action, options, ..
        }) => (action, options),
        other => panic!("expected Select modal for auxiliary-model, got {other:?}"),
    };
    assert!(options.contains(&"auxiliary".to_string()), "{options:?}");
    assert!(options.contains(&"primary".to_string()), "{options:?}");
    assert!(
        options.contains(&"deepseek-official/deepseek-flash".to_string()),
        "{options:?}"
    );

    let route_index = options
        .iter()
        .position(|option| option == "deepseek-official/deepseek-flash")
        .unwrap();
    super::modal::run_select_action(
        &mut app,
        action,
        route_index,
        Some("deepseek-official/deepseek-flash".to_string()),
    )
    .unwrap();
    wait_dsh_config(&mut app);

    let patch = dsh_patch_text(temp.path());
    assert!(patch.contains("auxiliary-model-session-title"), "{patch}");
    assert!(patch.contains("provider: deepseek-official"), "{patch}");
    assert!(patch.contains("model: deepseek-flash"), "{patch}");

    // Also edit reasoningEffort via Select modal.
    app.dsh_config_field_index = 1;
    super::keys_dsh_config::handle_dsh_config_key(&mut app, KeyCode::Enter);
    let (action, options) = match app.modal.take() {
        Some(app::Modal::Select {
            action, options, ..
        }) => (action, options),
        other => panic!("expected Select modal for reasoningEffort, got {other:?}"),
    };
    assert!(options.contains(&"off".to_string()), "{options:?}");
    let off_index = options.iter().position(|option| option == "off").unwrap();
    super::modal::run_select_action(&mut app, action, off_index, Some("off".to_string())).unwrap();
    wait_dsh_config(&mut app);

    let patch = dsh_patch_text(temp.path());
    assert!(
        patch.contains("reasoningEffort: 'off'") || patch.contains("reasoningEffort: off"),
        "{patch}"
    );
}

// --- DSH official DeepSeek API key (task-16) ---

fn dsh_official_app(home: &Path) -> app::App {
    let mut app = app::App::new(home.to_path_buf());
    app.dsh_active_profile = Some("desktop".to_string());
    app.screen = app::Screen::DshDesktop;
    super::refresh::refresh_dsh(&mut app);
    app
}

fn dsh_credentials_refs(home: &Path) -> HashMap<String, String> {
    droidgear_core::dsh::read_dsh_credentials_for_home(home)
        .unwrap()
        .refs
}

fn open_official_key_dialog(app: &mut app::App) -> (String, app::InputAction) {
    super::keys_dsh::handle_dsh_key(app, KeyCode::Char('o'));
    let Some(app::Modal::Input {
        is_secret,
        action,
        title,
        value,
        ..
    }) = app.modal.take()
    else {
        panic!("expected secret input dialog, got {:?}", app.modal);
    };
    assert!(is_secret);
    assert!(value.is_empty());
    (title, action)
}

#[test]
fn dsh_official_key_default_ref_saves_and_shows_status() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(temp.path(), "[]\n");
    let mut app = dsh_official_app(temp.path());
    assert_eq!(app.dsh_official_api_key_env, "DEEPSEEK_API_KEY");
    assert!(!app.dsh_official_api_key_configured);

    let (title, action) = open_official_key_dialog(&mut app);
    assert!(title.contains("DEEPSEEK_API_KEY"), "{title}");
    assert!(matches!(action, app::InputAction::DshSetOfficialApiKey));
    super::modal::run_input_action(&mut app, action, "sk-official".to_string()).unwrap();

    assert_eq!(
        dsh_credentials_refs(temp.path())
            .get("DEEPSEEK_API_KEY")
            .map(String::as_str),
        Some("sk-official")
    );
    assert!(
        app.toast_message().contains("Saved DEEPSEEK_API_KEY"),
        "{}",
        app.toast_message()
    );
    assert!(app.dsh_official_api_key_configured);

    let rendered = render_visible(&app, 100, 30);
    assert!(rendered.contains("o: DeepSeek official key"), "{rendered}");
    assert!(
        rendered.contains("DeepSeek official key: configured"),
        "{rendered}"
    );
    assert!(rendered.contains("(DEEPSEEK_API_KEY)"), "{rendered}");
}

#[test]
fn dsh_official_key_uses_configured_api_key_env_ref() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(
        temp.path(),
        "- id: llm-deepseek\n  name: '@deepseek-ai/dsh-llm-deepseek-api-key'\n  config:\n    apiKeyEnv: MY_DS_KEY\n",
    );
    let mut app = dsh_official_app(temp.path());
    assert_eq!(app.dsh_official_api_key_env, "MY_DS_KEY");

    let (title, action) = open_official_key_dialog(&mut app);
    assert!(title.contains("MY_DS_KEY"), "{title}");
    super::modal::run_input_action(&mut app, action, "sk-custom".to_string()).unwrap();

    let refs = dsh_credentials_refs(temp.path());
    assert_eq!(refs.get("MY_DS_KEY").map(String::as_str), Some("sk-custom"));
    assert!(!refs.contains_key("DEEPSEEK_API_KEY"));
    assert!(app.dsh_official_api_key_configured);
}

#[test]
fn dsh_official_key_empty_value_clears_ref() {
    let temp = TempDir::new().unwrap();
    dsh_config_write_profile(temp.path(), "[]\n");
    droidgear_core::dsh::save_dsh_credential_ref_for_home(
        temp.path(),
        "DEEPSEEK_API_KEY",
        "sk-old",
    )
    .unwrap();
    let mut app = dsh_official_app(temp.path());
    assert!(app.dsh_official_api_key_configured);

    let (_, action) = open_official_key_dialog(&mut app);
    super::modal::run_input_action(&mut app, action, String::new()).unwrap();

    let refs = dsh_credentials_refs(temp.path());
    assert!(!refs.contains_key("DEEPSEEK_API_KEY"), "{refs:?}");
    assert!(
        app.toast_message().contains("Cleared DEEPSEEK_API_KEY"),
        "{}",
        app.toast_message()
    );
    assert!(!app.dsh_official_api_key_configured);
}

#[test]
fn format_session_detail_includes_token_and_cache_breakdown() {
    let detail = droidgear_core::sessions::SessionDetail {
        id: "sess-1".to_string(),
        title: "Cache check".to_string(),
        project: "-work-repo".to_string(),
        model: "claude-opus".to_string(),
        cwd: "/work/repo".to_string(),
        modified_at: 0.0,
        token_usage: droidgear_core::sessions::TokenUsage {
            input_tokens: 1_000.0,
            output_tokens: 500.0,
            cache_creation_tokens: 2_000.0,
            cache_read_tokens: 7_000.0,
            thinking_tokens: 250.0,
        },
        inclusive_token_usage: Some(droidgear_core::sessions::TokenUsage {
            input_tokens: 1_500.0,
            output_tokens: 1_000.0,
            cache_creation_tokens: 2_500.0,
            cache_read_tokens: 16_000.0,
            thinking_tokens: 300.0,
        }),
        messages: Vec::new(),
    };

    let formatted = super::actions::format_session_detail(&detail);
    assert!(
        formatted.contains("Tokens: 10.5K total (Input: 10.0K, Output: 500, Thinking: 250)"),
        "{formatted}"
    );
    assert!(
        formatted.contains(
            "Cache: 70.0% hit (Read: 7.0K [70.0%], Write: 2.0K [20.0%], Uncached: 1.0K [10.0%])"
        ),
        "{formatted}"
    );
    assert!(
        formatted.contains(
            "Incl. Subagents: 21.0K total (Input: 20.0K, Output: 1.0K, Thinking: 300), Cache hit: 80.0%"
        ),
        "{formatted}"
    );
}

#[test]
fn format_codex_dsh_and_pi_session_details_include_token_and_cache_breakdown() {
    let codex_detail = droidgear_core::codex_sessions::CodexSessionDetail {
        id: "codex-1".to_string(),
        title: "Codex cache".to_string(),
        cwd: "/work/repo".to_string(),
        model: "gpt-5.4".to_string(),
        model_provider: "openai".to_string(),
        modified_at: 0.0,
        token_usage: droidgear_core::codex_sessions::CodexTokenUsage {
            input_tokens: 100_000.0,
            output_tokens: 2_000.0,
            cache_creation_tokens: 0.0,
            cache_read_tokens: 80_000.0,
            reasoning_tokens: 500.0,
            total_tokens: 102_000.0,
        },
        messages: Vec::new(),
    };
    let codex_formatted = super::actions::format_codex_session_detail(&codex_detail);
    assert!(
        codex_formatted
            .contains("Tokens: 102.0K total (Input: 100.0K, Output: 2.0K, Thinking: 500)"),
        "{codex_formatted}"
    );
    assert!(
        codex_formatted.contains(
            "Cache: 80.0% hit (Read: 80.0K [80.0%], Write: 0 [0.0%], Uncached: 20.0K [20.0%])"
        ),
        "{codex_formatted}"
    );

    let dsh_detail = droidgear_core::dsh_sessions::DshSessionDetail {
        summary: droidgear_core::dsh_sessions::DshSessionSummary {
            id: "dsh-1".to_string(),
            title: "Dsh cache".to_string(),
            project: "/work/repo".to_string(),
            model: "deepseek-flash".to_string(),
            model_provider: "deepseek-official".to_string(),
            modified_at: 0.0,
            token_usage: droidgear_core::dsh_sessions::DshTokenUsage {
                input_tokens: 20_000.0,
                output_tokens: 5_000.0,
                cache_read_tokens: 180_000.0,
                cache_creation_tokens: 0.0,
                total_tokens: 205_000.0,
            },
            path: "/tmp/session.v4.jsonl.zstd".to_string(),
        },
        messages: Vec::new(),
    };
    let dsh_formatted = super::actions::format_dsh_session_detail(&dsh_detail);
    assert!(
        dsh_formatted.contains("Tokens: 205.0K total (Input: 200.0K, Output: 5.0K)"),
        "{dsh_formatted}"
    );
    assert!(
        dsh_formatted.contains(
            "Cache: 90.0% hit (Read: 180.0K [90.0%], Write: 0 [0.0%], Uncached: 20.0K [10.0%])"
        ),
        "{dsh_formatted}"
    );

    let pi_detail = droidgear_core::pi_sessions::PiSessionDetail {
        summary: droidgear_core::pi_sessions::PiSessionSummary {
            id: "pi-1".to_string(),
            title: "Pi cache".to_string(),
            project: "/work/repo".to_string(),
            model: "gpt-5".to_string(),
            model_provider: "openai".to_string(),
            modified_at: 0.0,
            message_count: 2,
            token_usage: droidgear_core::pi_sessions::PiTokenUsage {
                input_tokens: 1_000.0,
                output_tokens: 500.0,
                cache_read_tokens: 3_000.0,
                cache_creation_tokens: 1_000.0,
                reasoning_tokens: 200.0,
                total_tokens: 5_500.0,
                cost: 0.04,
            },
            path: "/tmp/session.jsonl".to_string(),
        },
        messages: Vec::new(),
    };
    let pi_formatted = super::actions::format_pi_session_detail(&pi_detail);
    assert!(
        pi_formatted.contains("Tokens: 5.5K total (Input: 5.0K, Output: 500, Thinking: 200)"),
        "{pi_formatted}"
    );
    assert!(
        pi_formatted.contains(
            "Cache: 60.0% hit (Read: 3.0K [60.0%], Write: 1.0K [20.0%], Uncached: 1.0K [20.0%])"
        ),
        "{pi_formatted}"
    );
    assert!(pi_formatted.contains("Cost: $0.04"), "{pi_formatted}");
}

// --- Hermes sessions ---

fn hermes_session_summary() -> droidgear_core::hermes_sessions::HermesSessionSummary {
    droidgear_core::hermes_sessions::HermesSessionSummary {
        id: "local-abc".to_string(),
        title: "Summarize the article".to_string(),
        source: "cli".to_string(),
        model: "gpt-5".to_string(),
        model_provider: "openai".to_string(),
        project: "/work/demo".to_string(),
        started_at: 1_700_000_000_000.0,
        modified_at: 1_700_000_060_000.0,
        message_count: 2,
        tool_call_count: 1,
        token_usage: droidgear_core::hermes_sessions::HermesTokenUsage {
            input_tokens: 1_000.0,
            output_tokens: 500.0,
            cache_read_tokens: 3_000.0,
            cache_creation_tokens: 1_000.0,
            reasoning_tokens: 200.0,
            total_tokens: 5_500.0,
            cost: 0.04,
        },
        pinned: false,
        archived: false,
        parent_session_id: None,
        profile: "default".to_string(),
    }
}

#[test]
fn hermes_is_in_hermes_nav_group() {
    let group = app::App::group_of_screen(app::Screen::HermesSessions)
        .expect("HermesSessions should be a nav item");
    assert_eq!(app::App::nav_groups()[group].label, "Hermes");
    assert!(app::App::nav_groups()[group]
        .items
        .iter()
        .any(|(label, screen)| *label == "Sessions" && *screen == app::Screen::HermesSessions));
}

#[test]
fn hermes_sessions_state_initializes_and_clamps() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    assert!(app.hermes_sessions.is_empty());
    assert_eq!(app.hermes_sessions_index, 0);

    app.hermes_sessions = vec![hermes_session_summary()];
    app.hermes_sessions_index = 5;
    app.clamp_indices();
    assert_eq!(app.hermes_sessions_index, 0);
}

#[test]
fn hermes_sessions_key_routes_view_action() {
    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.hermes_sessions = vec![hermes_session_summary()];

    let view = super::keys_hermes_sessions::handle_hermes_sessions_key(&mut app, KeyCode::Enter);
    match view {
        Some(super::Action::ViewHermesSession { id }) => assert_eq!(id, "local-abc"),
        other => panic!("expected ViewHermesSession action, got {other:?}"),
    }

    // Read-only surface: `d` must not open a delete confirmation.
    super::keys_hermes_sessions::handle_hermes_sessions_key(&mut app, KeyCode::Char('d'));
    assert!(app.modal.is_none());

    let down = super::keys_hermes_sessions::handle_hermes_sessions_key(&mut app, KeyCode::Down);
    assert!(down.is_none());
    assert_eq!(app.hermes_sessions_index, 1);
    app.clamp_indices();
    assert_eq!(app.hermes_sessions_index, 0);
}

#[test]
fn format_hermes_session_detail_reports_tokens_and_roles() {
    let detail = droidgear_core::hermes_sessions::HermesSessionDetail {
        summary: hermes_session_summary(),
        messages: vec![droidgear_core::hermes_sessions::HermesSessionMessage {
            id: "message-1".to_string(),
            role: "tool".to_string(),
            tool_name: Some("terminal".to_string()),
            content: vec![droidgear_core::sessions::ContentBlock {
                content_type: "text".to_string(),
                text: Some("command output".to_string()),
                thinking: None,
            }],
            timestamp: "2023-11-14T22:13:20.000Z".to_string(),
            is_active: true,
        }],
        usage_breakdown: vec![
            droidgear_core::sessions::SessionUsageBreakdown {
                label: String::new(),
                detail: None,
                model: "gpt-5".to_string(),
                model_provider: "openai".to_string(),
                call_count: Some(4),
                token_usage: hermes_session_summary().token_usage.to_token_usage(),
                cost: 0.04,
            },
            droidgear_core::sessions::SessionUsageBreakdown {
                label: "title_generation".to_string(),
                detail: None,
                model: "gpt-5-mini".to_string(),
                model_provider: "openai".to_string(),
                call_count: Some(1),
                token_usage: droidgear_core::sessions::TokenUsage {
                    input_tokens: 200.0,
                    output_tokens: 20.0,
                    ..Default::default()
                },
                cost: 0.0,
            },
        ],
    };

    let formatted = super::actions::format_hermes_session_detail(&detail);
    assert!(formatted.contains("Source: cli"), "{formatted}");
    assert!(formatted.contains("Messages: 2"), "{formatted}");
    assert!(formatted.contains("Tool calls: 1"), "{formatted}");
    assert!(
        formatted.contains("Tokens: 5.5K total (Input: 5.0K, Output: 500, Thinking: 200)"),
        "{formatted}"
    );
    assert!(formatted.contains("Cost: $0.04"), "{formatted}");
    // Auxiliary task rows explain why the session total exceeds the transcript.
    assert!(
        formatted.contains("Usage by task (220 outside the transcript):"),
        "{formatted}"
    );
    assert!(
        formatted.contains("  conversation: openai/gpt-5, 4 calls, 5.5K tok, $0.04"),
        "{formatted}"
    );
    assert!(
        formatted.contains("  title_generation: openai/gpt-5-mini, 1 calls, 220 tok"),
        "{formatted}"
    );
    assert!(
        formatted.contains("[tool | active | 2023-11-14T22:13:20.000Z] · terminal"),
        "{formatted}"
    );
    assert!(formatted.contains("command output"), "{formatted}");
}

#[test]
fn format_hermes_session_detail_skips_empty_usage_breakdown() {
    let detail = droidgear_core::hermes_sessions::HermesSessionDetail {
        summary: hermes_session_summary(),
        messages: Vec::new(),
        usage_breakdown: Vec::new(),
    };

    let formatted = super::actions::format_hermes_session_detail(&detail);
    assert!(!formatted.contains("Usage by task"), "{formatted}");
}

#[test]
fn antigravity_tui_config_mcp_and_sessions_flow() {
    let temp = TempDir::new().unwrap();
    let mut app = app::App::new(temp.path().to_path_buf());

    // Toggle terminal sandbox on CLI Settings screen.
    app.screen = app::Screen::AntigravityConfig;
    refresh_screen_data(&mut app);
    app.antigravity_cli_field_index = 6; // enableTerminalSandbox
    handle_key(&mut app, KeyCode::Char(' '));
    let snapshot =
        droidgear_core::antigravity::read_antigravity_config_for_home(temp.path()).unwrap();
    assert!(snapshot.cli.enable_terminal_sandbox);

    // Toggle Desktop ADC setting on Desktop screen.
    app.screen = app::Screen::AntigravityDesktop;
    refresh_screen_data(&mut app);
    app.antigravity_desktop_field_index = 4; // enableAdc
    handle_key(&mut app, KeyCode::Char(' '));
    let snapshot =
        droidgear_core::antigravity::read_antigravity_config_for_home(temp.path()).unwrap();
    assert_eq!(snapshot.desktop.enable_adc, Some(true));

    // Add and toggle a shared MCP server via modal input + Space key.
    app.screen = app::Screen::AntigravityMcp;
    refresh_screen_data(&mut app);
    modal::run_input_action(
        &mut app,
        app::InputAction::AntigravityAddMcpHttp,
        "docs https://mcp.example.com/mcp".to_string(),
    )
    .unwrap();
    assert_eq!(app.antigravity_mcp_servers.len(), 1);
    assert!(!app.antigravity_mcp_servers[0].config.disabled);

    handle_key(&mut app, KeyCode::Char(' '));
    assert!(app.antigravity_mcp_servers[0].config.disabled);

    // Filter Antigravity sessions by source.
    app.screen = app::Screen::AntigravitySessions;
    app.antigravity_sessions = vec![
        droidgear_core::antigravity_sessions::AntigravitySessionSummary {
            id: "c1".to_string(),
            title: "CLI chat".to_string(),
            preview: String::new(),
            source: "cli".to_string(),
            project: "/work".to_string(),
            project_id: "default-cli-project".to_string(),
            status: "idle".to_string(),
            step_count: 2,
            model: "gemini-4-neon-high".to_string(),
            modified_at: 1700000000000.0,
            last_user_input_at: 1700000000000.0,
            token_usage: droidgear_core::sessions::TokenUsage::default(),
            parent_conversation_id: None,
            nesting_depth: 0,
            agent_name: None,
            has_transcript: true,
        },
        droidgear_core::antigravity_sessions::AntigravitySessionSummary {
            id: "d1".to_string(),
            title: "Desktop chat".to_string(),
            preview: String::new(),
            source: "desktop".to_string(),
            project: "/docs".to_string(),
            project_id: "proj".to_string(),
            status: "idle".to_string(),
            step_count: 2,
            model: "gemini-4-neon-high".to_string(),
            modified_at: 1700000000000.0,
            last_user_input_at: 1700000000000.0,
            token_usage: droidgear_core::sessions::TokenUsage::default(),
            parent_conversation_id: None,
            nesting_depth: 0,
            agent_name: None,
            has_transcript: true,
        },
        droidgear_core::antigravity_sessions::AntigravitySessionSummary {
            id: "sub1".to_string(),
            title: "Subagent task".to_string(),
            preview: String::new(),
            source: "desktop".to_string(),
            project: "/docs".to_string(),
            project_id: "proj".to_string(),
            status: "idle".to_string(),
            step_count: 2,
            model: "gemini-4-neon-high".to_string(),
            modified_at: 1700000000000.0,
            last_user_input_at: 1700000000000.0,
            token_usage: droidgear_core::sessions::TokenUsage::default(),
            parent_conversation_id: Some("d1".to_string()),
            nesting_depth: 1,
            agent_name: Some("research".to_string()),
            has_transcript: true,
        },
    ];
    // Subagents (nesting_depth > 0) are hidden by default.
    assert_eq!(app.antigravity_filtered_sessions().len(), 2);
    handle_key(&mut app, KeyCode::Char('f'));
    assert_eq!(app.antigravity_sessions_filter, "cli");
    assert_eq!(app.antigravity_filtered_sessions().len(), 1);
    handle_key(&mut app, KeyCode::Char('f'));
    assert_eq!(app.antigravity_sessions_filter, "desktop");
    assert_eq!(app.antigravity_filtered_sessions().len(), 1);

    // Toggle subagent visibility with `s`.
    handle_key(&mut app, KeyCode::Char('s'));
    assert!(!app.antigravity_hide_subagents);
    assert_eq!(app.antigravity_filtered_sessions().len(), 2);

    // `v` views clean conversation (`include_tools: false`), `V` views full trace (`include_tools: true`).
    assert!(matches!(
        handle_key(&mut app, KeyCode::Char('v')),
        Some(Action::ViewAntigravitySession {
            include_tools: false,
            ..
        })
    ));
    assert!(matches!(
        handle_key(&mut app, KeyCode::Char('V')),
        Some(Action::ViewAntigravitySession {
            include_tools: true,
            ..
        })
    ));
}

#[test]
fn antigravity_config_renders_display_preview_on_wide_and_hides_on_narrow() {
    use ratatui::{backend::TestBackend, Terminal};

    let mut app = app::App::new(PathBuf::from("/tmp/test-home"));
    app.screen = app::Screen::AntigravityConfig;
    let mut cfg = droidgear_core::antigravity::AntigravityConfigSnapshot::default();
    cfg.cli.color_scheme = Some("tokyo night".to_string());
    cfg.cli.show_thinking = true;
    cfg.cli.verbosity = Some("high".to_string());
    cfg.cli.editor_mode = Some("vim".to_string());
    cfg.cli.usage_indicators = vec!["context".to_string(), "quota".to_string()];
    cfg.cli.show_tips = true;
    app.antigravity_config = Some(cfg);

    // Wide terminal (>= 96 cols): shows side-by-side Display Preview panel.
    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| crate::ui::draw(f, &app)).unwrap();
    let wide_text: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect();
    assert!(
        wide_text.contains("Display Preview (tokyo night)"),
        "expected wide viewport to render Display Preview panel"
    );
    assert!(wide_text.contains("NORMAL"));
    assert!(wide_text.contains("Thought for 2.1s"));

    // Narrow terminal (< 96 cols): omits preview panel cleanly without panicking.
    let narrow_backend = TestBackend::new(70, 24);
    let mut narrow_terminal = Terminal::new(narrow_backend).unwrap();
    narrow_terminal.draw(|f| crate::ui::draw(f, &app)).unwrap();
    let narrow_text: String = narrow_terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect();
    assert!(!narrow_text.contains("Display Preview"));
}

#[test]
fn pi_subscriptions_screen_navigation_actions_and_rendering() {
    use ratatui::{backend::TestBackend, Terminal};

    let temp = TempDir::new().unwrap();
    let mut app = app::App::new(temp.path().to_path_buf());
    app.screen = app::Screen::Pi;
    refresh_pi(&mut app);

    // Open embedded subscriptions screen via `S`
    handle_key(&mut app, KeyCode::Char('S'));
    assert_eq!(app.screen, app::Screen::PiSubscriptions);
    let status = app
        .pi_subscriptions
        .as_ref()
        .expect("subscriptions status loaded");
    assert_eq!(status.catalog[0].provider_id, "google-ai-ultra");

    // Render screen cleanly with TestBackend
    let backend = TestBackend::new(120, 30);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| crate::ui::draw(f, &app)).unwrap();
    let rendered: String = terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|cell| cell.symbol())
        .collect();
    assert!(rendered.contains("Pi Subscriptions (auth.json)"));
    assert!(rendered.contains("Google AI Ultra plan"));
    assert!(rendered.contains("google-ai-ultra"));

    // `l` dispatches interactive OAuth login for google-ai-ultra
    let login_action = handle_key(&mut app, KeyCode::Char('l'));
    assert!(matches!(
        login_action,
        Some(Action::PiLoginSubscription {
            ref provider_id,
            use_api_key: false,
            no_browser: false,
        }) if provider_id == "google-ai-ultra"
    ));

    // `b` dispatches --no-browser login
    let no_browser_action = handle_key(&mut app, KeyCode::Char('b'));
    assert!(matches!(
        no_browser_action,
        Some(Action::PiLoginSubscription {
            ref provider_id,
            use_api_key: false,
            no_browser: true,
        }) if provider_id == "google-ai-ultra"
    ));

    // `k` rejects API key on OAuth-only google-ai-ultra
    handle_key(&mut app, KeyCode::Char('k'));
    assert!(app.modal.is_none());
    assert!(app.toast_message().contains("OAuth"));

    // `v` dispatches auth check, `t` dispatches connection test
    assert!(matches!(
        handle_key(&mut app, KeyCode::Char('v')),
        Some(Action::PiCheckSubscriptionAuth { ref provider_id }) if provider_id == "google-ai-ultra"
    ));
    assert!(matches!(
        handle_key(&mut app, KeyCode::Char('t')),
        Some(Action::TestPiSubscription { ref provider_id, model_id: None }) if provider_id == "google-ai-ultra"
    ));

    // Enter opens default-model picker and saves settings.json
    handle_key(&mut app, KeyCode::Enter);
    assert!(matches!(
        app.modal,
        Some(app::Modal::Select {
            action: app::SelectAction::PiPickSubscriptionModelDefault { ref provider_id },
            ..
        }) if provider_id == "google-ai-ultra"
    ));
    handle_key(&mut app, KeyCode::Enter);
    let settings = droidgear_core::pi::read_pi_settings_for_home(temp.path()).unwrap();
    assert_eq!(
        settings.default_provider.as_deref(),
        Some("google-ai-ultra")
    );
    assert_eq!(settings.default_model.as_deref(), Some("gemini-4-hydrogen"));

    // `o` creates a safe google-ai-ultra overlay in current profile and opens PiProvider
    handle_key(&mut app, KeyCode::Char('o'));
    assert_eq!(app.screen, app::Screen::PiProvider);
    assert_eq!(
        app.pi_current_provider_id().as_deref(),
        Some("google-ai-ultra")
    );
    let detail = app.pi_detail.as_ref().unwrap();
    let overlay = &detail.providers["google-ai-ultra"];
    assert_eq!(overlay.api.as_deref(), Some("google-interactions"));
    assert!(overlay.auth_header.is_none());
    assert!(overlay.api_key.is_none());

    // API selector on PiProvider includes google-interactions
    app.pi_provider_field_index = 1;
    handle_key(&mut app, KeyCode::Enter);
    match &app.modal {
        Some(app::Modal::Select { options, .. }) => {
            assert!(options.contains(&"google-interactions".to_string()));
        }
        other => panic!("expected Select modal, got {other:?}"),
    }
    handle_key(&mut app, KeyCode::Esc);

    // Save API key for a plan API-key subscription (`zai`) and confirm logout modal
    app.screen = app::Screen::PiSubscriptions;
    refresh_pi_subscriptions(&mut app);
    let zai_idx = app
        .pi_subscriptions
        .as_ref()
        .unwrap()
        .catalog
        .iter()
        .position(|c| c.provider_id == "zai")
        .unwrap();
    app.pi_subscription_index = zai_idx;
    handle_key(&mut app, KeyCode::Char('k'));
    assert!(matches!(
        app.modal,
        Some(app::Modal::Input {
            is_secret: true,
            action: app::InputAction::PiSaveSubscriptionApiKey { ref provider_id },
            ..
        }) if provider_id == "zai"
    ));
    if let Some(app::Modal::Input { value, .. }) = &mut app.modal {
        *value = "zai-plan-key".to_string();
    }
    handle_key(&mut app, KeyCode::Enter);
    let auth_path = droidgear_core::pi_subscriptions::pi_auth_path_for_home(temp.path()).unwrap();
    let auth_text = std::fs::read_to_string(auth_path).unwrap();
    assert!(auth_text.contains("zai-plan-key"));

    handle_key(&mut app, KeyCode::Char('d'));
    assert!(matches!(
        app.modal,
        Some(app::Modal::Confirm {
            action: app::ConfirmAction::PiLogoutSubscription { ref provider_id },
            ..
        }) if provider_id == "zai"
    ));
}

#[test]
fn main_favorite_key_pins_coding_agents_in_fifo_order_and_persists() {
    let home = TempDir::new().unwrap();
    let mut app = app::App::new(home.path().to_path_buf());
    assert!(app.favorite_agents.is_empty());

    // Select Antigravity and press 'f' -> pins to index 0, cursor follows it
    let agy_idx = app
        .ordered_nav_groups()
        .iter()
        .position(|g| g.id == "antigravity")
        .unwrap();
    app.nav_index = agy_idx;
    super::keys_main::handle_main_key(&mut app, KeyCode::Char('f'));
    assert_eq!(app.favorite_agents, vec!["antigravity"]);
    assert_eq!(app.nav_index, 0);
    assert_eq!(app.ordered_nav_groups()[0].id, "antigravity");

    // Select Claude and press 'f' -> pins to index 1 (FIFO), cursor follows to index 1
    let claude_idx = app
        .ordered_nav_groups()
        .iter()
        .position(|g| g.id == "claude")
        .unwrap();
    app.nav_index = claude_idx;
    super::keys_main::handle_main_key(&mut app, KeyCode::Char('f'));
    assert_eq!(app.favorite_agents, vec!["antigravity", "claude"]);
    assert_eq!(app.nav_index, 1);
    assert_eq!(app.ordered_nav_groups()[0].id, "antigravity");
    assert_eq!(app.ordered_nav_groups()[1].id, "claude");
    assert_eq!(app.ordered_nav_groups()[2].id, "droid");

    // System groups (Channels, Paths) cannot be favorited
    let channels_idx = app
        .ordered_nav_groups()
        .iter()
        .position(|g| g.id == "channels")
        .unwrap();
    app.nav_index = channels_idx;
    super::keys_main::handle_main_key(&mut app, KeyCode::Char('f'));
    assert_eq!(app.favorite_agents, vec!["antigravity", "claude"]);
    assert_eq!(app.nav_index, channels_idx);

    // Reload App from the same home dir -> favorites persist in ~/.droidgear/settings.json
    let mut reloaded = app::App::new(home.path().to_path_buf());
    assert_eq!(reloaded.favorite_agents, vec!["antigravity", "claude"]);
    assert_eq!(reloaded.ordered_nav_groups()[0].id, "antigravity");
    assert_eq!(reloaded.ordered_nav_groups()[1].id, "claude");

    // Unpin Antigravity -> Claude becomes index 0 and cursor follows Antigravity back
    reloaded.nav_index = 0;
    super::keys_main::handle_main_key(&mut reloaded, KeyCode::Char('f'));
    assert_eq!(reloaded.favorite_agents, vec!["claude"]);
    assert_eq!(reloaded.ordered_nav_groups()[0].id, "claude");
    assert_eq!(
        reloaded.ordered_nav_groups()[reloaded.nav_index].id,
        "antigravity"
    );
}

#[test]
fn omp_sessions_is_exposed_in_omp_nav_group() {
    let group =
        app::App::group_of_screen(app::Screen::OmpSessions).expect("OmpSessions in nav group");
    assert_eq!(app::App::nav_groups()[group].label, "OMP");
    assert!(app::App::nav_targets()
        .iter()
        .any(|(label, screen)| label == "omp: sessions" && *screen == app::Screen::OmpSessions));
}

#[test]
fn tui_single_session_export_supports_filtering_recent_turns_sorting_and_file_write() {
    use droidgear_core::session_export::{
        ExportableBlock, ExportableMessage, ExportableSession, SessionExportRole,
        SessionExportSortOrder, SessionExportTool,
    };
    use droidgear_core::sessions::TokenUsage;

    let home = TempDir::new().unwrap();
    let mut app = app::App::new(home.path().to_path_buf());
    app.screen = app::Screen::Sessions;

    let session = ExportableSession {
        tool: SessionExportTool::Droid,
        id: "sess-12345678".to_string(),
        title: "TUI Export Session".to_string(),
        project: "/work/demo".to_string(),
        model: "claude-sonnet-4-5".to_string(),
        model_provider: String::new(),
        source: String::new(),
        modified_at: 1_766_630_400_000.0,
        token_usage: TokenUsage::default(),
        inclusive_token_usage: None,
        cost: None,
        usage_breakdown: Vec::new(),
        total_turns: 2,
        messages: vec![
            ExportableMessage {
                index: 0,
                turn_index: 1,
                id: "m1".to_string(),
                role: SessionExportRole::User,
                raw_role: "user".to_string(),
                timestamp: "2026-12-25T01:00:00Z".to_string(),
                model: None,
                tool_name: None,
                exit_code: None,
                is_error: false,
                is_active: true,
                blocks: vec![ExportableBlock::Text("First turn question".to_string())],
            },
            ExportableMessage {
                index: 1,
                turn_index: 1,
                id: "m2".to_string(),
                role: SessionExportRole::Assistant,
                raw_role: "assistant".to_string(),
                timestamp: "2026-12-25T01:00:02Z".to_string(),
                model: None,
                tool_name: None,
                exit_code: None,
                is_error: false,
                is_active: true,
                blocks: vec![ExportableBlock::Text("First turn answer".to_string())],
            },
            ExportableMessage {
                index: 2,
                turn_index: 2,
                id: "m3".to_string(),
                role: SessionExportRole::User,
                raw_role: "user".to_string(),
                timestamp: "2026-12-25T01:01:00Z".to_string(),
                model: None,
                tool_name: None,
                exit_code: None,
                is_error: false,
                is_active: true,
                blocks: vec![ExportableBlock::Text("Second turn question".to_string())],
            },
            ExportableMessage {
                index: 3,
                turn_index: 2,
                id: "m4".to_string(),
                role: SessionExportRole::Assistant,
                raw_role: "assistant".to_string(),
                timestamp: "2026-12-25T01:01:03Z".to_string(),
                model: None,
                tool_name: None,
                exit_code: None,
                is_error: false,
                is_active: true,
                blocks: vec![ExportableBlock::Text("Second turn answer".to_string())],
            },
        ],
    };

    app.session_export = Some(app::TuiSessionExportState::new(
        app::Screen::Sessions,
        session,
    ));
    app.screen = app::Screen::SessionExport;

    // Press '1' -> quick select last 1 turn (indices 2 and 3) and focus cursor on index 2
    super::keys_main::handle_key(&mut app, KeyCode::Char('1'));
    assert_eq!(app.session_export.as_ref().unwrap().exported_count(), 2);
    assert_eq!(app.session_export.as_ref().unwrap().cursor, 2);
    assert!(!app.session_export.as_ref().unwrap().include_metadata);
    assert!(!app.session_export.as_ref().unwrap().include_thinking);
    assert!(!app.session_export.as_ref().unwrap().include_tools);
    assert!(app.session_export.as_ref().unwrap().include_timestamps);

    // Press 'o' -> toggle sort order to Desc
    super::keys_main::handle_key(&mut app, KeyCode::Char('o'));
    assert_eq!(
        app.session_export.as_ref().unwrap().sort_order,
        SessionExportSortOrder::Desc
    );

    // Write file via execute_single_export_write
    let out_file = home.path().join("exported.md");
    super::keys_session_export::execute_single_export_write(&mut app, &out_file.to_string_lossy())
        .unwrap();

    assert_eq!(app.screen, app::Screen::Sessions);
    let written = std::fs::read_to_string(&out_file).unwrap();
    assert!(written.contains("# TUI Export Session"));
    assert!(!written.contains("First turn question"));
    assert!(written.find("## #4 · Assistant").unwrap() < written.find("## #3 · User").unwrap());
}
