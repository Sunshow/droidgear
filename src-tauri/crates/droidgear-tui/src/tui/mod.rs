#![allow(clippy::question_mark)]

use crate::{app, editor, ui};
use anyhow::Context;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use serde::{de::DeserializeOwned, Serialize};
use similar::TextDiff;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;
use tempfile::{NamedTempFile, TempDir};

mod actions;
mod copilot_import;
mod keys_antigravity;
mod keys_channels;
mod keys_claude;
mod keys_codex;
mod keys_codex_auth;
mod keys_codex_sessions;
mod keys_copilot;
mod keys_droid_settings;
mod keys_dsh;
mod keys_dsh_config;
mod keys_dsh_sessions;
mod keys_factory;
mod keys_factory_auth;
mod keys_hermes;
mod keys_hermes_sessions;
mod keys_main;
mod keys_mcp;
mod keys_minimax;
mod keys_missions;
mod keys_omp;
mod keys_omp_sessions;
mod keys_openclaw;
mod keys_opencode;
mod keys_paths;
mod keys_pi;
mod keys_pi_sessions;
mod keys_session_export;
mod keys_sessions;
mod keys_specs;
mod keys_trusted_folders;
mod minimax_import;
mod modal;
mod refresh;
mod utils;

#[cfg(test)]
mod tests;

pub use utils::list_antigravity_run_targets;
pub use utils::list_claude_temporary_run_targets;
pub use utils::list_codex_temporary_run_targets;
pub use utils::list_copilot_temporary_run_targets;
pub use utils::list_droid_run_targets;
pub use utils::list_minimax_run_targets;
pub use utils::preview_claude_temporary_run_from_file;
pub use utils::run_antigravity_run;
pub use utils::run_claude_temporary_run_from_file;
pub use utils::run_codex_temporary_run_for_selector;
pub use utils::run_copilot_temporary_run_for_selector;
pub use utils::run_droid_run_for_settings_name;
pub use utils::run_minimax_run;

use actions::{read_to_string_if_exists, run_action};
use keys_antigravity::{
    handle_antigravity_cli_key, handle_antigravity_config_key, handle_antigravity_desktop_key,
    handle_antigravity_mcp_key, handle_antigravity_permissions_key,
    handle_antigravity_sessions_key, handle_antigravity_workspaces_key,
};
use keys_channels::{handle_channels_edit_key, handle_channels_key};
use keys_claude::{handle_claude_key, handle_claude_settings_detail_key};
use keys_codex::{handle_codex_key, handle_codex_profile_key, handle_codex_provider_key};
use keys_codex_sessions::handle_codex_sessions_key;
use keys_copilot::handle_copilot_key;
use keys_droid_settings::handle_droid_settings_files_key;
use keys_dsh::{handle_dsh_key, handle_dsh_model_key, handle_dsh_provider_key};
use keys_dsh_config::handle_dsh_config_key;
use keys_dsh_sessions::handle_dsh_sessions_key;
use keys_factory::{handle_factory_key, handle_factory_model_key, normalize_factory_models};
use keys_hermes::{handle_hermes_key, handle_hermes_profile_key, handle_hermes_provider_key};
use keys_hermes_sessions::handle_hermes_sessions_key;
use keys_main::handle_key;
use keys_mcp::{
    handle_mcp_args_key, handle_mcp_key, handle_mcp_key_values_key, handle_mcp_server_key,
};
use keys_minimax::{
    handle_minimax_cli_key, handle_minimax_key, handle_minimax_model_key,
    handle_minimax_provider_key, handle_minimax_runtime_key, handle_minimax_sessions_key,
};
use keys_missions::handle_missions_key;
use keys_omp::{
    handle_omp_key, handle_omp_profile_key, handle_omp_provider_key, handle_omp_providers_key,
};
use keys_omp_sessions::handle_omp_sessions_key;
use keys_openclaw::{
    handle_openclaw_helpers_key, handle_openclaw_key, handle_openclaw_model_key,
    handle_openclaw_profile_key, handle_openclaw_provider_key, handle_openclaw_subagent_detail_key,
    handle_openclaw_subagents_key, openclaw_update_subagent,
};
use keys_opencode::{
    handle_opencode_key, handle_opencode_model_key, handle_opencode_profile_key,
    handle_opencode_provider_key,
};
use keys_paths::handle_paths_key;
use keys_pi::{
    handle_pi_key, handle_pi_model_key, handle_pi_profile_key, handle_pi_provider_key,
    handle_pi_subscriptions_key,
};
use keys_pi_sessions::handle_pi_sessions_key;
use keys_session_export::{handle_session_batch_export_key, handle_session_export_key};
use keys_sessions::handle_sessions_key;
use keys_specs::handle_specs_key;
use keys_trusted_folders::handle_trusted_folders_key;
use modal::handle_modal_key;
use refresh::*;
use utils::{
    apply_factory_reasoning, factory_model_id, factory_reasoning_effort, factory_reasoning_format,
    insert_char_at, preview_codex_apply, preview_codex_temporary_run, preview_droid_run,
    preview_openclaw_apply, preview_opencode_apply, remove_char_at, run_antigravity_cli,
    run_codex_temporary_run, run_copilot_temporary_run, run_droid_run, run_minimax_cli,
};

type UiTerminal = Terminal<CrosstermBackend<io::Stdout>>;
const APP_IDENTIFIER: &str = "com.droidgear.app";

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> anyhow::Result<Self> {
        enable_raw_mode().context("enable raw mode")?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture).context("enter alt screen")?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen, DisableMouseCapture);
    }
}

#[derive(Debug, Clone)]
enum Action {
    EditFactoryModels,
    EditCodexProfile {
        id: String,
    },
    EditCopilotProfile {
        id: String,
    },
    EditOpenCodeProfile {
        id: String,
    },
    EditOpenClawProfile {
        id: String,
    },
    PreviewDroidRun {
        settings_path: String,
    },
    RunDroidRun {
        settings_path: String,
    },
    PreviewClaudeRun {
        name: String,
    },
    RunClaudeRun {
        name: String,
        skip_dangerous: bool,
    },
    PreviewCodexApply {
        id: String,
    },
    PreviewCodexRun {
        id: String,
    },
    RunCodexRun {
        id: String,
    },
    RunCopilotRun {
        id: String,
    },
    PreviewOpenCodeApply {
        id: String,
    },
    PreviewOpenClawApply {
        id: String,
    },
    TestPiProvider {
        provider_id: String,
        config: Box<droidgear_core::pi::PiProviderConfig>,
    },
    PiLoginSubscription {
        provider_id: String,
        use_api_key: bool,
        no_browser: bool,
    },
    PiCheckSubscriptionAuth {
        provider_id: String,
    },
    TestPiSubscription {
        provider_id: String,
        model_id: Option<String>,
    },
    FetchDshModels {
        provider_id: String,
    },
    ViewSession {
        path: String,
    },
    ViewCodexSession {
        path: String,
    },
    ViewPiSession {
        path: String,
    },
    ViewOmpSession {
        path: String,
    },
    ViewDshSession {
        path: String,
    },
    ViewHermesSession {
        id: String,
    },
    EditSpec {
        path: String,
    },
    EditChannels,
    EditChannelAuth {
        id: String,
    },
    SetActiveSettingsFile {
        name: Option<String>,
    },
    SetActiveClaudeSettingsFile {
        name: Option<String>,
    },
    /// Run a real generation request against one MiniMax provider model.
    TestMinimaxProvider {
        provider_id: String,
        provider: Box<droidgear_core::minimax::MinimaxProvider>,
        model_id: String,
    },
    ViewMinimaxSession {
        path: String,
    },
    /// Point the MiniMax defaultModel at one custom provider model.
    SetMinimaxDefaultModel {
        provider_id: String,
        model_id: String,
    },
    /// Hand the terminal over to the mcode CLI.
    RunMinimaxCli,
    /// Open one Antigravity MCP server JSON in $EDITOR.
    EditAntigravityMcp {
        name: String,
    },
    /// View one Antigravity session transcript in pager (read-only).
    ViewAntigravitySession {
        id: String,
        source: String,
        include_tools: bool,
    },
    /// Hand the terminal over to `agy` (optionally `--resume <id>`).
    RunAntigravityCli {
        conversation_id: Option<String>,
    },
    /// Open generated Markdown preview in `$PAGER`.
    PreviewSessionExportMarkdown {
        markdown: String,
    },
}

pub fn run(app: &mut app::App) -> anyhow::Result<()> {
    let _guard = TerminalGuard::enter()?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend).context("create terminal")?;

    refresh_screen_data(app);

    while !app.should_quit {
        poll_dsh_config_refresh(app);
        app.clamp_indices();
        terminal.draw(|f| ui::draw(f, app)).context("draw")?;

        if event::poll(Duration::from_millis(200)).context("poll event")? {
            if let Event::Key(key) = event::read().context("read event")? {
                if key.kind == KeyEventKind::Press {
                    if let Some(action) = handle_key(app, key.code) {
                        if let Err(e) = run_action_with_terminal(&mut terminal, app, action) {
                            app.set_toast(e.to_string(), true);
                        }
                        refresh_screen_data(app);
                    }
                }
            }
        }
    }

    Ok(())
}

fn run_action_with_terminal(
    terminal: &mut UiTerminal,
    app: &mut app::App,
    action: Action,
) -> anyhow::Result<()> {
    suspend_terminal(terminal)?;
    let result = run_action(app, action);
    // If the action set should_quit (e.g. temp run), do NOT resume the
    // terminal — the TUI is about to exit and Claude should own the console.
    if app.should_quit {
        // Flush stdout so any remaining output is written before exit.
        let _ = io::stdout().flush();
        return result;
    }
    let resume_result = resume_terminal(terminal);

    resume_result?;
    result
}

fn suspend_terminal(terminal: &mut UiTerminal) -> anyhow::Result<()> {
    disable_raw_mode().context("disable raw mode")?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )
    .context("leave alt screen")?;
    Ok(())
}

fn resume_terminal(terminal: &mut UiTerminal) -> anyhow::Result<()> {
    execute!(
        terminal.backend_mut(),
        EnterAlternateScreen,
        EnableMouseCapture
    )
    .context("enter alt screen")?;
    enable_raw_mode().context("enable raw mode")?;
    terminal.clear().context("clear terminal")?;
    Ok(())
}

fn refresh_screen_data(app: &mut app::App) {
    match app.screen {
        app::Screen::Main | app::Screen::FeatureList => {}
        app::Screen::Paths => refresh_paths(app),
        app::Screen::Factory => refresh_factory(app),
        app::Screen::FactoryModel => {}
        app::Screen::Mcp => refresh_mcp(app),
        app::Screen::McpServer | app::Screen::McpArgs | app::Screen::McpKeyValues => {}
        app::Screen::ClaudeSettings => refresh_claude(app),
        app::Screen::ClaudeSettingsDetail => {
            // The detail JSON is managed in-memory by modal handlers;
            // re-reading the file here would overwrite unsaved edits.
        }
        app::Screen::Codex => refresh_codex(app),
        app::Screen::CodexProfile | app::Screen::CodexProvider => {
            refresh_codex(app);
            refresh_codex_detail(app);
        }
        app::Screen::OpenCode => refresh_opencode(app),
        app::Screen::OpenCodeProfile
        | app::Screen::OpenCodeProvider
        | app::Screen::OpenCodeModel => {
            refresh_opencode(app);
            refresh_opencode_detail(app);
        }
        app::Screen::OpenClaw => refresh_openclaw(app),
        app::Screen::OpenClawProfile
        | app::Screen::OpenClawProvider
        | app::Screen::OpenClawModel
        | app::Screen::OpenClawHelpers => {
            refresh_openclaw(app);
            refresh_openclaw_detail(app);
        }
        app::Screen::OpenClawSubagents | app::Screen::OpenClawSubagentDetail => {
            refresh_openclaw_subagents(app);
        }
        app::Screen::Pi => refresh_pi(app),
        app::Screen::PiSubscriptions => refresh_pi_subscriptions(app),
        app::Screen::PiProfile | app::Screen::PiProvider | app::Screen::PiModel => {
            refresh_pi(app);
            refresh_pi_detail(app);
        }
        app::Screen::Omp => refresh_omp(app),
        app::Screen::OmpProfile => {
            refresh_omp(app);
            refresh_omp_detail(app);
        }
        app::Screen::OmpProviders | app::Screen::OmpProvider => refresh_omp_custom_providers(app),
        app::Screen::OmpSessions => refresh_omp_sessions(app),
        app::Screen::DshDesktop
        | app::Screen::DshWeb
        | app::Screen::DshProvider
        | app::Screen::DshModel => {
            refresh_dsh(app);
        }
        app::Screen::DshConfig => {
            // The snapshot is composed on a worker thread; only kick one off
            // when this screen has nothing to show yet.
            if app.dsh_config_snapshot.is_none() && !app.dsh_config_loading {
                request_dsh_config_refresh(app);
            }
        }
        app::Screen::Hermes => refresh_hermes(app),
        app::Screen::HermesProfile | app::Screen::HermesProvider => {
            refresh_hermes(app);
            refresh_hermes_detail(app);
        }
        app::Screen::HermesSessions => refresh_hermes_sessions(app),
        app::Screen::Sessions => refresh_sessions(app),
        app::Screen::CodexSessions => refresh_codex_sessions(app),
        app::Screen::Copilot => refresh_copilot(app),
        app::Screen::PiSessions => refresh_pi_sessions(app),
        app::Screen::DshSessions => refresh_dsh_sessions(app),
        app::Screen::Specs => refresh_specs(app),
        app::Screen::Channels => refresh_channels(app),
        app::Screen::ChannelsEdit => {}
        app::Screen::Missions => refresh_missions(app),
        app::Screen::DroidSettingsFiles => refresh_droid_settings_files(app),
        app::Screen::TrustedFolders => refresh_trusted_folders(app),
        app::Screen::FactoryAuth => keys_factory_auth::refresh_factory_auth(app),
        app::Screen::CodexAuth => keys_codex_auth::refresh_codex_auth(app),
        app::Screen::Minimax
        | app::Screen::MinimaxProvider
        | app::Screen::MinimaxModel
        | app::Screen::MinimaxRuntime => refresh_minimax(app),
        app::Screen::MinimaxSessions => refresh_minimax_sessions(app),
        app::Screen::MinimaxCli => refresh_minimax_cli(app),
        app::Screen::AntigravityConfig
        | app::Screen::AntigravityDesktop
        | app::Screen::AntigravityWorkspaces
        | app::Screen::AntigravityPermissions => refresh_antigravity_config(app),
        app::Screen::AntigravityMcp => refresh_antigravity_mcp(app),
        app::Screen::AntigravitySessions => refresh_antigravity_sessions(app),
        app::Screen::AntigravityCli => refresh_antigravity_cli(app),
        app::Screen::SessionExport | app::Screen::SessionBatchExport => {}
    }
}
