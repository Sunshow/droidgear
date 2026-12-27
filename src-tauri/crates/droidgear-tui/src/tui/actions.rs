use super::*;

pub(super) fn run_action(app: &mut app::App, action: Action) -> anyhow::Result<()> {
    match action {
        Action::EditFactoryModels => edit_factory_models(app),
        Action::EditCodexProfile { id } => {
            let profile = droidgear_core::codex::get_codex_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            let edited = edit_json_in_editor(&profile)?;
            droidgear_core::codex::save_codex_profile_for_home(&app.home_dir, edited)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        Action::EditCopilotProfile { id } => {
            let profile = droidgear_core::copilot::get_copilot_profile_for_home(&app.home_dir, &id)
                .map_err(anyhow::Error::msg)?;
            let edited = edit_json_in_editor(&profile)?;
            droidgear_core::copilot::save_copilot_profile_for_home(&app.home_dir, edited)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        Action::EditOpenCodeProfile { id } => {
            let profile =
                droidgear_core::opencode::get_opencode_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let edited = edit_json_in_editor(&profile)?;
            droidgear_core::opencode::save_opencode_profile_for_home(&app.home_dir, edited)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        Action::EditOpenClawProfile { id } => {
            let profile =
                droidgear_core::openclaw::get_openclaw_profile_for_home(&app.home_dir, &id)
                    .map_err(anyhow::Error::msg)?;
            let edited = edit_json_in_editor(&profile)?;
            droidgear_core::openclaw::save_openclaw_profile_for_home(&app.home_dir, edited)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        Action::PreviewDroidRun { settings_path } => {
            let preview = preview_droid_run(&app.home_dir, Path::new(&settings_path))?;
            open_text_in_pager(&preview)?;
            Ok(())
        }
        Action::RunDroidRun { settings_path } => {
            run_droid_run(&app.home_dir, Path::new(&settings_path))?;
            app.should_quit = true;
            Ok(())
        }
        Action::PreviewClaudeRun { name } => {
            let preview = preview_claude_temporary_run_from_file(&app.home_dir, &name)?;
            open_text_in_pager(&preview)?;
            Ok(())
        }
        Action::RunClaudeRun {
            name,
            skip_dangerous,
        } => {
            run_claude_temporary_run_from_file(&app.home_dir, &name, skip_dangerous)?;
            app.should_quit = true;
            Ok(())
        }
        Action::PreviewCodexApply { id } => {
            let diff = preview_codex_apply(&app.home_dir, &id)?;
            open_text_in_pager(&diff)?;
            Ok(())
        }
        Action::PreviewCodexRun { id } => {
            let preview = preview_codex_temporary_run(&app.home_dir, &id)?;
            open_text_in_pager(&preview)?;
            Ok(())
        }
        Action::RunCodexRun { id } => {
            run_codex_temporary_run(&app.home_dir, &id)?;
            app.should_quit = true;
            Ok(())
        }
        Action::RunCopilotRun { id } => {
            run_copilot_temporary_run(&app.home_dir, &id)?;
            app.should_quit = true;
            Ok(())
        }
        Action::PreviewOpenCodeApply { id } => {
            let diff = preview_opencode_apply(&app.home_dir, &id)?;
            open_text_in_pager(&diff)?;
            Ok(())
        }
        Action::PreviewOpenClawApply { id } => {
            let diff = preview_openclaw_apply(&app.home_dir, &id)?;
            open_text_in_pager(&diff)?;
            Ok(())
        }
        Action::TestPiProvider {
            provider_id,
            config,
        } => {
            let result = droidgear_core::pi::test_pi_provider_connection_for_home(
                &app.home_dir,
                &provider_id,
                *config,
            )
            .map_err(anyhow::Error::msg)?;
            if result.success {
                app.set_toast(
                    format!(
                        "Pi provider connected: {} / {} ({}ms)",
                        result.provider_id, result.model_id, result.latency_ms
                    ),
                    false,
                );
            } else {
                app.set_toast(
                    result
                        .error
                        .unwrap_or_else(|| "Pi provider test failed".to_string()),
                    true,
                );
            }
            Ok(())
        }
        Action::PiLoginSubscription {
            provider_id,
            use_api_key,
            no_browser,
        } => {
            droidgear_core::pi_subscriptions::run_pi_subscription_login_interactive_for_home(
                &app.home_dir,
                &provider_id,
                use_api_key,
                no_browser,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast(format!("Signed in to {provider_id}"), false);
            Ok(())
        }
        Action::PiCheckSubscriptionAuth { provider_id } => {
            let check = droidgear_core::pi_subscriptions::check_pi_subscription_auth_for_home(
                &app.home_dir,
                &provider_id,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast(check.message, check.status != "ready");
            Ok(())
        }
        Action::TestPiSubscription {
            provider_id,
            model_id,
        } => {
            let result = droidgear_core::pi::test_pi_subscription_connection_for_home(
                &app.home_dir,
                &provider_id,
                model_id.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            if result.success {
                app.set_toast(
                    format!(
                        "Pi subscription connected: {} / {} ({}ms)",
                        result.provider_id, result.model_id, result.latency_ms
                    ),
                    false,
                );
            } else {
                app.set_toast(
                    result
                        .error
                        .unwrap_or_else(|| "Pi subscription test failed".to_string()),
                    true,
                );
            }
            Ok(())
        }
        Action::FetchDshModels { provider_id } => {
            let config = droidgear_core::dsh::read_dsh_current_config_for_profile(
                &app.home_dir,
                app.dsh_active_profile.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;
            let Some(provider) = config.providers.get(&provider_id) else {
                return Err(anyhow::anyhow!("Provider not found"));
            };
            let base_url = provider
                .base_url
                .clone()
                .ok_or_else(|| anyhow::anyhow!("Base URL not set; configure it before fetching"))?;
            let env_name = provider
                .api_key_env
                .clone()
                .filter(|v| !v.trim().is_empty())
                .ok_or_else(|| {
                    anyhow::anyhow!("API key env var not set; configure it before fetching")
                })?;
            let credentials = droidgear_core::dsh::read_dsh_credentials_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let api_key = credentials
                .refs
                .get(&env_name)
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("No API key value for '{env_name}'"))?;

            let fetched = droidgear_core::dsh::fetch_dsh_models_blocking(
                &base_url,
                &api_key,
                provider.api.as_deref(),
            )
            .map_err(anyhow::Error::msg)?;

            let existing_ids: std::collections::HashSet<String> =
                provider.models.iter().map(|m| m.id.clone()).collect();
            let new_models: Vec<droidgear_core::dsh::DshModel> = fetched
                .into_iter()
                .filter(|m| !existing_ids.contains(&m.id))
                .collect();

            if new_models.is_empty() {
                app.set_toast("No new models from provider", false);
                return Ok(());
            }

            app.dsh_fetch_pending_models = Some(new_models);
            let selected = vec![true; app.dsh_fetch_pending_models.as_ref().map_or(0, |v| v.len())];
            app.pending_multi_selected = Some(selected.clone());
            let options: Vec<String> = app
                .dsh_fetch_pending_models
                .as_ref()
                .map(|models| models.iter().map(|m| m.id.clone()).collect())
                .unwrap_or_default();
            app.modal = Some(app::Modal::MultiSelect {
                title: "Select models to add (Tab/c: confirm)".to_string(),
                options,
                selected,
                index: 0,
                action: app::SelectAction::DshAddFetchedModels { provider_id },
            });
            Ok(())
        }
        Action::ViewSession { path } => {
            let detail =
                droidgear_core::sessions::get_session_detail_for_home(&app.home_dir, &path)
                    .map_err(anyhow::Error::msg)?;
            let text = format_session_detail(&detail);

            let mut temp = NamedTempFile::new().context("create temp file")?;
            temp.write_all(text.as_bytes()).context("write temp file")?;
            temp.flush().context("flush temp file")?;
            editor::open_in_pager(temp.path())?;
            Ok(())
        }
        Action::ViewCodexSession { path } => {
            let detail = droidgear_core::codex_sessions::get_codex_session_detail_for_home(
                &app.home_dir,
                &path,
            )
            .map_err(anyhow::Error::msg)?;
            let text = format_codex_session_detail(&detail);

            let mut temp = NamedTempFile::new().context("create temp file")?;
            temp.write_all(text.as_bytes()).context("write temp file")?;
            temp.flush().context("flush temp file")?;
            editor::open_in_pager(temp.path())?;
            Ok(())
        }
        Action::ViewPiSession { path } => {
            let detail =
                droidgear_core::pi_sessions::get_pi_session_detail_for_home(&app.home_dir, &path)
                    .map_err(anyhow::Error::msg)?;
            let text = format_pi_session_detail(&detail);

            let mut temp = NamedTempFile::new().context("create temp file")?;
            temp.write_all(text.as_bytes()).context("write temp file")?;
            temp.flush().context("flush temp file")?;
            editor::open_in_pager(temp.path())?;
            Ok(())
        }
        Action::ViewOmpSession { path } => {
            let detail =
                droidgear_core::omp_sessions::get_omp_session_detail_for_home(&app.home_dir, &path)
                    .map_err(anyhow::Error::msg)?;
            let text = format_omp_session_detail(&detail);
            open_text_in_pager(&text)?;
            Ok(())
        }
        Action::ViewDshSession { path } => {
            let detail =
                droidgear_core::dsh_sessions::get_dsh_session_detail_for_home(&app.home_dir, &path)
                    .map_err(anyhow::Error::msg)?;
            let text = format_dsh_session_detail(&detail);

            let mut temp = NamedTempFile::new().context("create temp file")?;
            temp.write_all(text.as_bytes()).context("write temp file")?;
            temp.flush().context("flush temp file")?;
            editor::open_in_pager(temp.path())?;
            Ok(())
        }
        Action::ViewHermesSession { id } => {
            let detail = droidgear_core::hermes_sessions::get_hermes_session_detail_for_home(
                &app.home_dir,
                &id,
            )
            .map_err(anyhow::Error::msg)?;
            let text = format_hermes_session_detail(&detail);

            let mut temp = NamedTempFile::new().context("create temp file")?;
            temp.write_all(text.as_bytes()).context("write temp file")?;
            temp.flush().context("flush temp file")?;
            editor::open_in_pager(temp.path())?;
            Ok(())
        }
        Action::EditSpec { path } => {
            let path = PathBuf::from(path);
            editor::open_in_editor(&path)?;
            Ok(())
        }
        Action::EditChannels => {
            let channels = droidgear_core::channel::load_channels_for_home(&app.home_dir)
                .map_err(anyhow::Error::msg)?;
            let edited: Vec<droidgear_core::channel::ApiChannel> = edit_json_in_editor(&channels)?;
            droidgear_core::channel::save_channels_for_home(&app.home_dir, edited)
                .map_err(anyhow::Error::msg)?;
            app.set_toast("Saved", false);
            Ok(())
        }
        Action::EditChannelAuth { id } => {
            let auth_dir = app.home_dir.join(".droidgear").join("auth");
            std::fs::create_dir_all(&auth_dir).context("create auth dir")?;
            let auth_path = auth_dir.join(format!("{id}.json"));
            if !auth_path.exists() {
                std::fs::write(
                    &auth_path,
                    "{\n  \"type\": \"api_key\",\n  \"api_key\": \"\"\n}\n",
                )
                .context("write auth template")?;
            }
            editor::open_in_editor(&auth_path)?;
            Ok(())
        }
        Action::SetActiveSettingsFile { name } => {
            droidgear_core::droid_settings_files::set_active_settings_file_for_home(
                &app.home_dir,
                name,
            )
            .map_err(|e| anyhow::anyhow!("{e}"))?;
            refresh_droid_settings_files(app);
            Ok(())
        }
        Action::TestMinimaxProvider {
            provider_id,
            provider,
            model_id,
        } => {
            let result = droidgear_core::minimax_test::test_minimax_provider_model(
                &provider_id,
                &provider,
                &model_id,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast(format_minimax_test_summary(&result), !result.success);
            let report = format_minimax_test_report(&result);
            let mut temp = NamedTempFile::new().context("create temp file")?;
            temp.write_all(report.as_bytes())
                .context("write temp file")?;
            temp.flush().context("flush temp file")?;
            editor::open_in_pager(temp.path())?;
            Ok(())
        }
        Action::SetMinimaxDefaultModel {
            provider_id,
            model_id,
        } => {
            // Models of a custom provider need the `custom_provider:` route
            // prefix; a bare provider/model is resolved against the managed
            // provider tree and rejected by mcode.
            let value =
                droidgear_core::minimax::custom_provider_model_reference(&provider_id, &model_id);
            droidgear_core::minimax::set_minimax_runtime_value_for_home(
                &app.home_dir,
                "defaultModel",
                Some(&value),
            )
            .map_err(anyhow::Error::msg)?;
            refresh_minimax(app);
            app.set_toast(format!("defaultModel = {value}"), false);
            Ok(())
        }
        Action::ViewMinimaxSession { path } => {
            let detail = droidgear_core::minimax_sessions::get_minimax_session_detail_for_home(
                &app.home_dir,
                &path,
            )
            .map_err(anyhow::Error::msg)?;
            let text = format_minimax_session_detail(&detail);

            let mut temp = NamedTempFile::new().context("create temp file")?;
            temp.write_all(text.as_bytes()).context("write temp file")?;
            temp.flush().context("flush temp file")?;
            editor::open_in_pager(temp.path())?;
            Ok(())
        }
        Action::RunMinimaxCli => {
            run_minimax_cli(&app.home_dir)?;
            app.should_quit = true;
            Ok(())
        }
        Action::EditAntigravityMcp { name } => {
            let servers = droidgear_core::antigravity_mcp::load_antigravity_mcp_servers_for_home(
                &app.home_dir,
            )
            .map_err(anyhow::Error::msg)?;
            let server = servers
                .into_iter()
                .find(|s| s.name == name)
                .ok_or_else(|| anyhow::anyhow!("MCP server '{name}' not found"))?;
            let edited: droidgear_core::antigravity_mcp::AntigravityMcpServer =
                edit_json_in_editor(&server)?;
            droidgear_core::antigravity_mcp::save_antigravity_mcp_server_for_home(
                &app.home_dir,
                edited,
            )
            .map_err(anyhow::Error::msg)?;
            app.set_toast(format!("Saved MCP server '{name}'"), false);
            Ok(())
        }
        Action::ViewAntigravitySession {
            id,
            source,
            include_tools,
        } => {
            let detail =
                droidgear_core::antigravity_sessions::get_antigravity_session_detail_for_home(
                    &app.home_dir,
                    &id,
                    &source,
                )
                .map_err(anyhow::Error::msg)?;
            let text = format_antigravity_session_detail(&detail, include_tools);
            open_text_in_pager(&text)?;
            Ok(())
        }
        Action::RunAntigravityCli { conversation_id } => {
            run_antigravity_cli(&app.home_dir, conversation_id.as_deref())?;
            app.should_quit = true;
            Ok(())
        }
        Action::SetActiveClaudeSettingsFile { name } => {
            let active_label = name.clone().unwrap_or_else(|| "Global".to_string());
            droidgear_core::claude_settings_files::set_active_settings_file_for_home(
                &app.home_dir,
                name,
            )
            .map_err(|e| anyhow::anyhow!("{e}"))?;
            refresh_claude(app);
            app.set_toast(format!("Active: {active_label}"), false);
            Ok(())
        }
        Action::PreviewSessionExportMarkdown { markdown } => {
            open_text_in_pager(&markdown)?;
            Ok(())
        }
    }
}

/// One-line summary of a MiniMax connectivity test.
pub(super) fn format_minimax_test_summary(
    result: &droidgear_core::minimax_test::MinimaxProviderTestResult,
) -> String {
    let status = result
        .http_status
        .map(|status| status.to_string())
        .unwrap_or_else(|| "-".to_string());
    if result.success {
        format!(
            "MiniMax OK {}/{} HTTP {status} {}ms matched={} endpoint={}",
            result.provider_id,
            result.model_id,
            result.latency_ms,
            if result.matched_prompt { "yes" } else { "no" },
            result.endpoint
        )
    } else {
        format!(
            "MiniMax FAILED {}/{} HTTP {status} endpoint={} err={}",
            result.provider_id,
            result.model_id,
            result.endpoint,
            result.error.as_deref().unwrap_or("unknown error")
        )
    }
}

/// Full (already sanitized) report of a MiniMax connectivity test.
pub(super) fn format_minimax_test_report(
    result: &droidgear_core::minimax_test::MinimaxProviderTestResult,
) -> String {
    let mut out = String::from("MiniMax connectivity test\n\n");
    out.push_str(&format!("Provider: {}\n", result.provider_id));
    out.push_str(&format!("Model: {}\n", result.model_id));
    out.push_str(&format!("API: {}\n", result.api));
    out.push_str(&format!("Endpoint: {}\n", result.endpoint));
    out.push_str(&format!(
        "HTTP status: {}\n",
        result
            .http_status
            .map(|status| status.to_string())
            .unwrap_or_else(|| "-".to_string())
    ));
    out.push_str(&format!("Latency: {}ms\n", result.latency_ms));
    out.push_str(&format!(
        "Prompt matched: {}\n",
        if result.matched_prompt { "yes" } else { "no" }
    ));
    out.push_str(&format!(
        "Output truncated: {}\n",
        if result.output_truncated { "yes" } else { "no" }
    ));
    out.push_str(&format!(
        "Success: {}\n",
        if result.success { "yes" } else { "no" }
    ));
    if let Some(error) = result.error.as_deref() {
        out.push_str(&format!("Error: {error}\n"));
    }
    if let Some(text) = result.response_text.as_deref() {
        out.push_str("\n--- response ---\n");
        out.push_str(text);
        if !text.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

pub(super) fn format_minimax_session_detail(
    detail: &droidgear_core::minimax_sessions::MinimaxSessionDetail,
) -> String {
    let summary = &detail.summary;
    let mut out = String::new();
    out.push_str(&format!("Title: {}\n", summary.title));
    out.push_str(&format!("Model: {}\n", summary.model));
    out.push_str(&format!("Messages: {}\n", summary.message_count));
    append_token_detail_lines(&mut out, &summary.token_usage, None, Some(summary.cost));
    out.push('\n');

    for message in &detail.messages {
        out.push_str(&format!("[{}] {}\n", message.role, message.timestamp));
        for block in &message.content {
            match block.content_type.as_str() {
                "thinking" => {
                    if let Some(thinking) = block.thinking.as_deref() {
                        out.push_str("(thinking)\n");
                        out.push_str(thinking);
                        if !thinking.ends_with('\n') {
                            out.push('\n');
                        }
                    }
                }
                "toolCall" => {
                    out.push_str(&format!(
                        "(tool: {})\n",
                        block.tool_name.as_deref().unwrap_or("unknown")
                    ));
                    if let Some(call_id) = block.tool_call_id.as_deref() {
                        out.push_str(&format!("  id: {call_id}\n"));
                    }
                    if let Some(arguments) = block.arguments_preview.as_deref() {
                        out.push_str(&format!("  args: {arguments}\n"));
                    }
                    if block.is_error == Some(true) {
                        out.push_str("  (error)\n");
                    }
                }
                _ => {
                    if let Some(text) = block.text.as_deref() {
                        out.push_str(text);
                        if !text.ends_with('\n') {
                            out.push('\n');
                        }
                    }
                }
            }
        }
        out.push('\n');
    }

    out
}

fn format_compact_tokens(tokens: f64) -> String {
    let value = if tokens.is_finite() && tokens > 0.0 {
        tokens
    } else {
        0.0
    };
    if value >= 1_000_000.0 {
        format!("{:.1}M", value / 1_000_000.0)
    } else if value >= 1_000.0 {
        format!("{:.1}K", value / 1_000.0)
    } else {
        format!("{:.0}", value)
    }
}

fn format_session_token_summary(usage: &droidgear_core::sessions::TokenUsage) -> String {
    let total = format_compact_tokens(usage.total_tokens());
    let total_in = format_compact_tokens(usage.total_input_tokens());
    let output = format_compact_tokens(usage.output_tokens);
    let mut line = format!("{total} total (Input: {total_in}, Output: {output}");
    if usage.thinking_tokens > 0.0 {
        let thinking = format_compact_tokens(usage.thinking_tokens);
        line.push_str(&format!(", Thinking: {thinking}"));
    }
    line.push(')');
    line
}

fn format_session_cache_summary(usage: &droidgear_core::sessions::TokenUsage) -> String {
    match usage.cache_hit_rate() {
        Some(hit_rate) => {
            let read = format_compact_tokens(usage.cache_read_tokens);
            let write = format_compact_tokens(usage.cache_creation_tokens);
            let uncached = format_compact_tokens(usage.input_tokens);
            let write_rate = usage.cache_creation_rate().unwrap_or(0.0);
            let uncached_rate = usage.uncached_input_rate().unwrap_or(0.0);
            format!(
                "{hit_rate:.1}% hit (Read: {read} [{hit_rate:.1}%], Write: {write} [{write_rate:.1}%], Uncached: {uncached} [{uncached_rate:.1}%])"
            )
        }
        None => "-".to_string(),
    }
}

fn format_session_cost(cost: f64) -> String {
    if cost >= 0.01 {
        format!("${cost:.2}")
    } else {
        format!("${cost:.4}")
    }
}

fn append_token_detail_lines(
    out: &mut String,
    usage: &droidgear_core::sessions::TokenUsage,
    inclusive: Option<&droidgear_core::sessions::TokenUsage>,
    cost: Option<f64>,
) {
    out.push_str(&format!(
        "Tokens: {}\n",
        format_session_token_summary(usage)
    ));
    out.push_str(&format!("Cache: {}\n", format_session_cache_summary(usage)));
    if let Some(cost_val) = cost.filter(|c| c.is_finite() && *c > 0.0) {
        out.push_str(&format!("Cost: {}\n", format_session_cost(cost_val)));
    }
    if let Some(inclusive) = inclusive {
        let cache_hit = inclusive
            .cache_hit_rate()
            .map(|r| format!("{r:.1}%"))
            .unwrap_or_else(|| "-".to_string());
        out.push_str(&format!(
            "Incl. Subagents: {}, Cache hit: {cache_hit}\n",
            format_session_token_summary(inclusive)
        ));
    }
}

/// Renders the shared usage split (Hermes tasks, OMP auxiliary calls).
///
/// Kept to one line per row and skipped entirely when it would only restate
/// the headline totals, so the pager stays transcript-first.
fn append_usage_breakdown(
    out: &mut String,
    rows: &[droidgear_core::sessions::SessionUsageBreakdown],
) {
    use droidgear_core::sessions::SessionUsageBreakdown;
    if !SessionUsageBreakdown::is_informative(rows) {
        return;
    }
    let auxiliary = SessionUsageBreakdown::auxiliary_tokens(rows);
    if auxiliary > 0.0 {
        out.push_str(&format!(
            "Usage by task ({} outside the transcript):\n",
            format_compact_tokens(auxiliary)
        ));
    } else {
        out.push_str("Usage by task:\n");
    }
    for row in rows {
        let usage = &row.token_usage;
        let task = if row.label.is_empty() {
            "conversation"
        } else {
            row.label.as_str()
        };
        let model = if row.model_provider.is_empty() {
            row.model.clone()
        } else {
            format!("{}/{}", row.model_provider, row.model)
        };
        let calls = row
            .call_count
            .map(|count| format!(", {count} calls"))
            .unwrap_or_default();
        let hint = row
            .detail
            .as_deref()
            .map(|detail| format!(" ({detail})"))
            .unwrap_or_default();
        let cost = if row.cost > 0.0 {
            format!(", {}", format_session_cost(row.cost))
        } else {
            String::new()
        };
        out.push_str(&format!(
            "  {task}{hint}: {model}{calls}, {} tok{cost}\n",
            format_compact_tokens(usage.total_tokens())
        ));
    }
}

pub(super) fn format_session_detail(detail: &droidgear_core::sessions::SessionDetail) -> String {
    let mut out = String::new();
    out.push_str(&format!("Title: {}\n", detail.title));
    out.push_str(&format!("Project: {}\n", detail.project));
    out.push_str(&format!("Model: {}\n", detail.model));
    out.push_str(&format!("CWD: {}\n", detail.cwd));
    append_token_detail_lines(
        &mut out,
        &detail.token_usage,
        detail.inclusive_token_usage.as_ref(),
        None,
    );
    out.push('\n');

    for m in &detail.messages {
        out.push_str(&format!("[{}] {}\n", m.role, m.timestamp));
        for block in &m.content {
            if let Some(text) = block.text.as_deref() {
                out.push_str(text);
                if !text.ends_with('\n') {
                    out.push('\n');
                }
            }
            if let Some(thinking) = block.thinking.as_deref() {
                out.push_str("(thinking)\n");
                out.push_str(thinking);
                if !thinking.ends_with('\n') {
                    out.push('\n');
                }
            }
        }
        out.push('\n');
    }

    out
}

pub(super) fn format_hermes_session_detail(
    detail: &droidgear_core::hermes_sessions::HermesSessionDetail,
) -> String {
    let summary = &detail.summary;
    let mut out = String::new();
    out.push_str(&format!("Title: {}\n", summary.title));
    out.push_str(&format!("Source: {}\n", summary.source));
    out.push_str(&format!("Project: {}\n", summary.project));
    out.push_str(&format!("Model: {}\n", summary.model));
    out.push_str(&format!("Provider: {}\n", summary.model_provider));
    out.push_str(&format!("Messages: {}\n", summary.message_count));
    out.push_str(&format!("Tool calls: {}\n", summary.tool_call_count));
    append_token_detail_lines(
        &mut out,
        &summary.token_usage.to_token_usage(),
        None,
        Some(summary.token_usage.cost),
    );

    // Auxiliary calls (title/vision generation, approval, review, probes) are
    // billed to the session but never appear in the transcript.
    append_usage_breakdown(&mut out, &detail.usage_breakdown);
    out.push('\n');

    for message in &detail.messages {
        let state = if message.is_active {
            "active"
        } else {
            "compacted"
        };
        let mut header = format!("[{} | {} | {}]", message.role, state, message.timestamp);
        if let Some(name) = message.tool_name.as_deref() {
            header.push_str(&format!(" · {name}"));
        }
        out.push_str(&header);
        out.push('\n');
        for block in &message.content {
            if let Some(text) = block.text.as_deref() {
                if block.content_type == "toolCall" {
                    out.push_str("-> call: ");
                }
                out.push_str(text);
                if !text.ends_with('\n') {
                    out.push('\n');
                }
            }
            if let Some(thinking) = block.thinking.as_deref() {
                out.push_str("(thinking)\n");
                out.push_str(thinking);
                if !thinking.ends_with('\n') {
                    out.push('\n');
                }
            }
        }
        out.push('\n');
    }

    out
}

pub(super) fn format_pi_session_detail(
    detail: &droidgear_core::pi_sessions::PiSessionDetail,
) -> String {
    let summary = &detail.summary;
    let mut out = String::new();
    out.push_str(&format!("Title: {}\n", summary.title));
    out.push_str(&format!("Project: {}\n", summary.project));
    out.push_str(&format!("Model: {}\n", summary.model));
    out.push_str(&format!("Provider: {}\n", summary.model_provider));
    out.push_str(&format!("Messages: {}\n", summary.message_count));
    append_token_detail_lines(
        &mut out,
        &summary.token_usage.to_token_usage(),
        None,
        Some(summary.token_usage.cost),
    );
    out.push('\n');

    for message in &detail.messages {
        let branch = if message.is_active_branch {
            "active"
        } else {
            "other branch"
        };
        out.push_str(&format!(
            "[{} | {}] {}\n",
            message.role, branch, message.timestamp
        ));
        for block in &message.content {
            if let Some(text) = block.text.as_deref() {
                out.push_str(text);
                if !text.ends_with('\n') {
                    out.push('\n');
                }
            }
            if let Some(thinking) = block.thinking.as_deref() {
                out.push_str("(thinking)\n");
                out.push_str(thinking);
                if !thinking.ends_with('\n') {
                    out.push('\n');
                }
            }
        }
        out.push('\n');
    }

    out
}

pub(super) fn format_omp_session_detail(
    detail: &droidgear_core::omp_sessions::OmpSessionDetail,
) -> String {
    let summary = &detail.summary;
    let mut out = String::new();
    out.push_str(&format!("Title: {}\n", summary.title));
    out.push_str(&format!("Project: {}\n", summary.project));
    out.push_str(&format!("Model: {}\n", summary.model));
    out.push_str(&format!("Provider: {}\n", summary.model_provider));
    out.push_str(&format!("Messages: {}\n", summary.message_count));
    append_token_detail_lines(
        &mut out,
        &summary.token_usage.to_token_usage(),
        None,
        Some(summary.token_usage.cost),
    );
    append_usage_breakdown(&mut out, &detail.usage_breakdown);
    out.push('\n');

    for message in &detail.messages {
        let branch = if message.is_active_branch {
            "active"
        } else {
            "other branch"
        };
        out.push_str(&format!(
            "[{} | {}] {}\n",
            message.role, branch, message.timestamp
        ));
        for block in &message.content {
            if let Some(text) = block.text.as_deref() {
                if block.content_type == "toolCall" {
                    out.push_str("-> call: ");
                }
                out.push_str(text);
                if !text.ends_with('\n') {
                    out.push('\n');
                }
            }
            if let Some(thinking) = block.thinking.as_deref() {
                out.push_str("(thinking)\n");
                out.push_str(thinking);
                if !thinking.ends_with('\n') {
                    out.push('\n');
                }
            }
        }
        out.push('\n');
    }

    out
}

pub(super) fn format_dsh_session_detail(
    detail: &droidgear_core::dsh_sessions::DshSessionDetail,
) -> String {
    let summary = &detail.summary;
    let mut out = String::new();
    out.push_str(&format!("Title: {}\n", summary.title));
    out.push_str(&format!("Project: {}\n", summary.project));
    out.push_str(&format!("Model: {}\n", summary.model));
    out.push_str(&format!("Provider: {}\n", summary.model_provider));
    append_token_detail_lines(&mut out, &summary.token_usage.to_token_usage(), None, None);
    out.push('\n');

    for message in &detail.messages {
        out.push_str(&format!("[{}] {}\n", message.role, message.timestamp));
        for block in &message.content {
            if let Some(text) = block.text.as_deref() {
                out.push_str(text);
                if !text.ends_with('\n') {
                    out.push('\n');
                }
            }
            if let Some(thinking) = block.thinking.as_deref() {
                out.push_str("(thinking)\n");
                out.push_str(thinking);
                if !thinking.ends_with('\n') {
                    out.push('\n');
                }
            }
        }
        out.push('\n');
    }

    out
}

pub(super) fn format_codex_session_detail(
    detail: &droidgear_core::codex_sessions::CodexSessionDetail,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("Title: {}\n", detail.title));
    out.push_str(&format!("Model: {}\n", detail.model));
    out.push_str(&format!("Provider: {}\n", detail.model_provider));
    out.push_str(&format!("CWD: {}\n", detail.cwd));
    append_token_detail_lines(&mut out, &detail.token_usage.to_token_usage(), None, None);
    out.push('\n');

    for m in &detail.messages {
        out.push_str(&format!("[{}] {}\n", m.role, m.timestamp));
        for block in &m.content {
            if let Some(text) = block.text.as_deref() {
                out.push_str(text);
                if !text.ends_with('\n') {
                    out.push('\n');
                }
            }
            if let Some(thinking) = block.thinking.as_deref() {
                out.push_str("(thinking)\n");
                out.push_str(thinking);
                if !thinking.ends_with('\n') {
                    out.push('\n');
                }
            }
        }
        out.push('\n');
    }

    out
}

pub(super) fn format_antigravity_session_detail(
    detail: &droidgear_core::antigravity_sessions::AntigravitySessionDetail,
    include_tools: bool,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("Title: {}\n", detail.summary.title));
    out.push_str(&format!("ID: {}\n", detail.summary.id));
    out.push_str(&format!("Source: {}\n", detail.summary.source));
    if !detail.summary.model.is_empty() {
        out.push_str(&format!("Model: {}\n", detail.summary.model));
    }
    if !detail.summary.project.is_empty() {
        out.push_str(&format!("Workspace: {}\n", detail.summary.project));
    }
    append_token_detail_lines(&mut out, &detail.summary.token_usage, None, None);
    out.push('\n');

    for m in &detail.messages {
        if !include_tools {
            if m.role == "tool" {
                continue;
            }
            if m.role == "assistant"
                && !m.content.iter().any(|b| {
                    (b.content_type == "text"
                        && b.text.as_deref().is_some_and(|t| !t.trim().is_empty()))
                        || b.content_type == "image"
                })
            {
                continue;
            }
        }

        let model_suffix = m
            .model
            .as_deref()
            .map(|model| format!(" ({model})"))
            .unwrap_or_default();
        out.push_str(&format!("[{}]{model_suffix} {}\n", m.role, m.timestamp));
        for block in &m.content {
            if let Some(thinking) = block.thinking.as_deref() {
                if include_tools {
                    out.push_str("(thinking)\n");
                    out.push_str(thinking);
                    if !thinking.ends_with('\n') {
                        out.push('\n');
                    }
                }
            }
            if let Some(text) = block.text.as_deref() {
                if block.content_type == "tool_use" {
                    if include_tools {
                        out.push_str(&format!("  [tool] {text}\n"));
                    }
                } else {
                    out.push_str(text);
                    if !text.ends_with('\n') {
                        out.push('\n');
                    }
                }
            }
        }
        out.push('\n');
    }

    out
}

pub(super) fn edit_factory_models(app: &mut app::App) -> anyhow::Result<()> {
    let models = droidgear_core::factory_settings::load_custom_models_for_home(&app.home_dir)
        .map_err(anyhow::Error::msg)?;
    let edited: Vec<droidgear_core::factory_settings::CustomModel> = edit_json_in_editor(&models)?;
    droidgear_core::factory_settings::save_custom_models_for_home(&app.home_dir, edited)
        .map_err(anyhow::Error::msg)?;
    app.set_toast("Saved", false);
    Ok(())
}

pub(super) fn edit_json_in_editor<T>(value: &T) -> anyhow::Result<T>
where
    T: Serialize + DeserializeOwned,
{
    let mut temp = NamedTempFile::new().context("create temp file")?;
    let content = serde_json::to_string_pretty(value).context("serialize JSON")?;
    temp.write_all(content.as_bytes())
        .context("write temp file")?;
    temp.flush().context("flush temp file")?;

    editor::open_in_editor(temp.path())?;

    let edited = std::fs::read_to_string(temp.path()).context("read edited file")?;
    let parsed = serde_json::from_str(&edited).context("parse edited JSON")?;
    Ok(parsed)
}

pub(super) fn open_text_in_pager(text: &str) -> anyhow::Result<()> {
    let mut temp = NamedTempFile::new().context("create temp file")?;
    temp.write_all(text.as_bytes()).context("write temp file")?;
    temp.flush().context("flush temp file")?;
    editor::open_in_pager(temp.path())?;
    Ok(())
}

pub(super) fn read_to_string_if_exists(path: &Path) -> anyhow::Result<Option<String>> {
    if path.exists() {
        Ok(Some(
            std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?,
        ))
    } else {
        Ok(None)
    }
}
