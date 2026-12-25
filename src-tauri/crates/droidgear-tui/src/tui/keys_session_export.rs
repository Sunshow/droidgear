use droidgear_core::session_export::{
    self, BatchSessionExportRequest, BatchSessionExportTarget, SessionExportOptions,
    SessionExportRole, SessionExportSortOrder, SessionExportTool,
};

use super::*;

pub(super) fn open_single_session_export(
    app: &mut app::App,
    tool: SessionExportTool,
    key: &str,
    source: Option<&str>,
    title_override: Option<&str>,
) {
    match session_export::load_exportable_session_for_home(
        &app.home_dir,
        tool,
        key,
        source,
        title_override,
    ) {
        Ok(session) => {
            let origin = app.screen;
            app.session_export = Some(app::TuiSessionExportState::new(origin, session));
            app.screen = app::Screen::SessionExport;
            app.clear_toast();
        }
        Err(e) => app.set_toast(e, true),
    }
}

struct BatchItemSeed<'a> {
    uid: String,
    key: String,
    source: Option<String>,
    title: &'a str,
    project: &'a str,
    model_provider: &'a str,
    model: &'a str,
    modified_at: f64,
    has_usage: bool,
}

fn make_batch_item(seed: BatchItemSeed<'_>) -> app::TuiBatchSessionItem {
    let model_str = if !seed.model_provider.is_empty() && !seed.model.is_empty() {
        format!("{}/{}", seed.model_provider, seed.model)
    } else if !seed.model.is_empty() {
        seed.model.to_string()
    } else {
        seed.model_provider.to_string()
    };
    let trimmed = seed.title.trim();
    let is_empty = !seed.has_usage
        && (trimmed.is_empty() || trimmed == "New Session" || trimmed == "Untitled");
    let search_text = format!(
        "{} {} {} {} {}",
        seed.title,
        seed.uid,
        seed.project,
        model_str,
        seed.source.as_deref().unwrap_or("")
    )
    .to_lowercase();
    app::TuiBatchSessionItem {
        uid: seed.uid,
        key: seed.key,
        source: seed.source,
        title: seed.title.to_string(),
        project: seed.project.to_string(),
        model: model_str,
        modified_at: seed.modified_at,
        is_empty,
        search_text,
    }
}

pub(super) fn open_batch_session_export(app: &mut app::App, tool: SessionExportTool) {
    let items: Vec<app::TuiBatchSessionItem> = match tool {
        SessionExportTool::Droid => app
            .sessions
            .iter()
            .map(|s| {
                make_batch_item(BatchItemSeed {
                    uid: format!("{}:{}", s.id, s.path),
                    key: s.path.clone(),
                    source: None,
                    title: &s.title,
                    project: &s.project,
                    model_provider: "",
                    model: &s.model,
                    modified_at: s.modified_at,
                    has_usage: s.token_usage.has_usage(),
                })
            })
            .collect(),
        SessionExportTool::Codex => app
            .codex_sessions
            .iter()
            .map(|s| {
                make_batch_item(BatchItemSeed {
                    uid: format!("{}:{}", s.id, s.path),
                    key: s.path.clone(),
                    source: None,
                    title: &s.title,
                    project: &s.project,
                    model_provider: &s.model_provider,
                    model: &s.model,
                    modified_at: s.modified_at,
                    has_usage: s.token_usage.to_token_usage().has_usage(),
                })
            })
            .collect(),
        SessionExportTool::Pi => app
            .pi_sessions
            .iter()
            .map(|s| {
                make_batch_item(BatchItemSeed {
                    uid: format!("{}:{}", s.id, s.path),
                    key: s.path.clone(),
                    source: None,
                    title: &s.title,
                    project: &s.project,
                    model_provider: &s.model_provider,
                    model: &s.model,
                    modified_at: s.modified_at,
                    has_usage: s.token_usage.to_token_usage().has_usage(),
                })
            })
            .collect(),
        SessionExportTool::Dsh => app
            .dsh_sessions
            .iter()
            .map(|s| {
                make_batch_item(BatchItemSeed {
                    uid: format!("{}:{}", s.id, s.path),
                    key: s.path.clone(),
                    source: None,
                    title: &s.title,
                    project: &s.project,
                    model_provider: &s.model_provider,
                    model: &s.model,
                    modified_at: s.modified_at,
                    has_usage: s.token_usage.to_token_usage().has_usage(),
                })
            })
            .collect(),
        SessionExportTool::Omp => app
            .omp_sessions
            .iter()
            .map(|s| {
                make_batch_item(BatchItemSeed {
                    uid: format!("{}:{}", s.id, s.path),
                    key: s.path.clone(),
                    source: None,
                    title: &s.title,
                    project: &s.project,
                    model_provider: &s.model_provider,
                    model: &s.model,
                    modified_at: s.modified_at,
                    has_usage: s.token_usage.to_token_usage().has_usage(),
                })
            })
            .collect(),
        SessionExportTool::Hermes => app
            .hermes_sessions
            .iter()
            .map(|s| {
                make_batch_item(BatchItemSeed {
                    uid: s.id.clone(),
                    key: s.id.clone(),
                    source: (!s.source.is_empty()).then(|| s.source.clone()),
                    title: &s.title,
                    project: &s.project,
                    model_provider: &s.model_provider,
                    model: &s.model,
                    modified_at: s.modified_at,
                    has_usage: s.token_usage.to_token_usage().has_usage(),
                })
            })
            .collect(),
        SessionExportTool::Minimax => app
            .minimax_sessions
            .iter()
            .map(|s| {
                make_batch_item(BatchItemSeed {
                    uid: format!("{}:{}", s.id, s.path),
                    key: s.path.clone(),
                    source: None,
                    title: &s.title,
                    project: "",
                    model_provider: "",
                    model: &s.model,
                    modified_at: s.modified_at,
                    has_usage: s.token_usage.has_usage(),
                })
            })
            .collect(),
        SessionExportTool::Antigravity => app
            .antigravity_filtered_sessions()
            .into_iter()
            .map(|s| {
                let mut item = make_batch_item(BatchItemSeed {
                    uid: format!("{}:{}", s.source, s.id),
                    key: s.id.clone(),
                    source: Some(s.source.clone()),
                    title: &s.title,
                    project: &s.project,
                    model_provider: "",
                    model: &s.model,
                    modified_at: s.modified_at,
                    has_usage: true,
                });
                item.is_empty = !s.has_transcript && s.step_count == 0;
                item
            })
            .collect(),
    };

    if items.is_empty() {
        app.set_toast("No sessions available to export", true);
        return;
    }

    let origin = app.screen;
    app.session_batch_export = Some(app::TuiSessionBatchExportState::new(origin, tool, items));
    app.screen = app::Screen::SessionBatchExport;
    app.clear_toast();
}

fn cycle_role_filter(current: Option<SessionExportRole>) -> Option<SessionExportRole> {
    match current {
        None => Some(SessionExportRole::User),
        Some(SessionExportRole::User) => Some(SessionExportRole::Assistant),
        Some(SessionExportRole::Assistant) => Some(SessionExportRole::Tool),
        Some(SessionExportRole::Tool) => Some(SessionExportRole::System),
        Some(SessionExportRole::System) => None,
    }
}

pub(super) fn handle_session_export_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    let Some(ref mut state) = app.session_export else {
        app.go_back();
        return None;
    };

    match code {
        KeyCode::Esc | KeyCode::Char('q') => {
            app.go_back();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            let max = state.displayed_messages().len().saturating_sub(1);
            state.cursor = state.cursor.saturating_add(1).min(max);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            state.cursor = state.cursor.saturating_sub(1);
        }
        KeyCode::Char(' ') => {
            let target_idx = state
                .displayed_messages()
                .get(state.cursor)
                .map(|m| m.index);
            if let Some(idx) = target_idx {
                if !state.selected_indices.remove(&idx) {
                    state.selected_indices.insert(idx);
                }
            }
        }
        KeyCode::Char('a') => {
            let indices: Vec<usize> = state.displayed_messages().iter().map(|m| m.index).collect();
            state.selected_indices.extend(indices);
        }
        KeyCode::Char('x') => {
            state.selected_indices.clear();
        }
        KeyCode::Char('i') => {
            let indices: Vec<usize> = state.displayed_messages().iter().map(|m| m.index).collect();
            for idx in indices {
                if !state.selected_indices.remove(&idx) {
                    state.selected_indices.insert(idx);
                }
            }
        }
        KeyCode::Char('F') => {
            let indices = state
                .displayed_messages()
                .into_iter()
                .map(|m| m.index)
                .collect();
            state.selected_indices = indices;
        }
        KeyCode::Char('1') => apply_recent_turns(state, 1),
        KeyCode::Char('3') => apply_recent_turns(state, 3),
        KeyCode::Char('5') => apply_recent_turns(state, 5),
        KeyCode::Char('0') => apply_recent_turns(state, 10),
        KeyCode::Char('n') => {
            app.modal = Some(app::Modal::Input {
                title: "Select latest N turns".to_string(),
                value: "5".to_string(),
                cursor: usize::MAX,
                is_secret: false,
                action: app::InputAction::SessionExportSelectRecentTurns,
            });
        }
        KeyCode::Char('N') => {
            app.modal = Some(app::Modal::Input {
                title: "Select latest N messages".to_string(),
                value: "10".to_string(),
                cursor: usize::MAX,
                is_secret: false,
                action: app::InputAction::SessionExportSelectRecentMessages,
            });
        }
        KeyCode::Char('o') => {
            state.sort_order = match state.sort_order {
                SessionExportSortOrder::Asc => SessionExportSortOrder::Desc,
                SessionExportSortOrder::Desc => SessionExportSortOrder::Asc,
            };
        }
        KeyCode::Char('/') => {
            let current = state.keyword.clone();
            app.modal = Some(app::Modal::Input {
                title: "Filter messages by keyword (empty clears)".to_string(),
                value: current,
                cursor: usize::MAX,
                is_secret: false,
                action: app::InputAction::SessionExportSetKeyword,
            });
        }
        KeyCode::Char('f') => {
            state.role_filter = cycle_role_filter(state.role_filter);
            state.cursor = 0;
        }
        KeyCode::Char('m') => state.include_metadata = !state.include_metadata,
        KeyCode::Char('t') => state.include_thinking = !state.include_thinking,
        KeyCode::Char('w') => state.include_tools = !state.include_tools,
        KeyCode::Char('b') => state.only_active = !state.only_active,
        KeyCode::Char('p') => {
            let opts = state.render_options();
            if state.session.resolve_export_messages(&opts).is_empty() {
                app.set_toast("Select at least one message to preview", true);
                return None;
            }
            let md = session_export::render_session_markdown(&state.session, &opts);
            return Some(Action::PreviewSessionExportMarkdown { markdown: md });
        }
        KeyCode::Enter | KeyCode::Char('s') => {
            if state.exported_count() == 0 {
                app.set_toast("Select at least one message to export", true);
                return None;
            }
            let filename = session_export::suggest_session_filename(&state.session);
            let base_dir = app
                .last_session_export_dir
                .clone()
                .unwrap_or_else(|| app.home_dir.clone());
            let default_path = base_dir.join(filename).to_string_lossy().to_string();
            app.modal = Some(app::Modal::Input {
                title: "Export Markdown to file path".to_string(),
                value: default_path,
                cursor: usize::MAX,
                is_secret: false,
                action: app::InputAction::SessionExportWriteFile,
            });
        }
        _ => {}
    }
    None
}

fn focus_first_selected_cursor(state: &mut app::TuiSessionExportState) {
    if let Some(pos) = state
        .displayed_messages()
        .iter()
        .position(|m| state.selected_indices.contains(&m.index))
    {
        state.cursor = pos;
    }
}

pub(super) fn apply_recent_turns(state: &mut app::TuiSessionExportState, turns: usize) {
    let opts = state.filter_options();
    let indices = state.session.indices_for_recent_turns(turns, &opts);
    state.selected_indices = indices.into_iter().collect();
    focus_first_selected_cursor(state);
}

pub(super) fn apply_recent_messages(state: &mut app::TuiSessionExportState, count: usize) {
    let opts = state.filter_options();
    let indices = state.session.indices_for_recent_messages(count, &opts);
    state.selected_indices = indices.into_iter().collect();
    focus_first_selected_cursor(state);
}

fn cycle_optional_string(current: &Option<String>, values: &[String]) -> Option<String> {
    if values.is_empty() {
        return None;
    }
    match current {
        None => Some(values[0].clone()),
        Some(cur) => {
            let pos = values.iter().position(|v| v == cur);
            match pos {
                Some(idx) if idx + 1 < values.len() => Some(values[idx + 1].clone()),
                _ => None,
            }
        }
    }
}

pub(super) fn handle_session_batch_export_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    let Some(ref mut state) = app.session_batch_export else {
        app.go_back();
        return None;
    };

    match code {
        KeyCode::Esc | KeyCode::Char('q') => {
            app.go_back();
        }
        KeyCode::Down | KeyCode::Char('j') => {
            let max = state.filtered_items().len().saturating_sub(1);
            state.cursor = state.cursor.saturating_add(1).min(max);
        }
        KeyCode::Up | KeyCode::Char('k') => {
            state.cursor = state.cursor.saturating_sub(1);
        }
        KeyCode::Char(' ') => {
            let target_uid = state
                .filtered_items()
                .get(state.cursor)
                .map(|i| i.uid.clone());
            if let Some(uid) = target_uid {
                if !state.selected_uids.remove(&uid) {
                    state.selected_uids.insert(uid);
                }
            }
        }
        KeyCode::Char('a') | KeyCode::Char('F') => {
            let uids: Vec<String> = state
                .filtered_items()
                .into_iter()
                .map(|i| i.uid.clone())
                .collect();
            state.selected_uids = uids.into_iter().collect();
        }
        KeyCode::Char('x') => {
            state.selected_uids.clear();
        }
        KeyCode::Char('i') => {
            let uids: Vec<String> = state
                .filtered_items()
                .into_iter()
                .map(|i| i.uid.clone())
                .collect();
            for uid in uids {
                if !state.selected_uids.remove(&uid) {
                    state.selected_uids.insert(uid);
                }
            }
        }
        KeyCode::Char('5') => select_recent_batch_sessions(state, 5),
        KeyCode::Char('0') => select_recent_batch_sessions(state, 10),
        KeyCode::Char('N') => {
            app.modal = Some(app::Modal::Input {
                title: "Select latest N filtered sessions".to_string(),
                value: "10".to_string(),
                cursor: usize::MAX,
                is_secret: false,
                action: app::InputAction::SessionBatchExportSelectRecentSessions,
            });
        }
        KeyCode::Char('/') => {
            let current = state.keyword.clone();
            app.modal = Some(app::Modal::Input {
                title: "Filter sessions by keyword (empty clears)".to_string(),
                value: current,
                cursor: usize::MAX,
                is_secret: false,
                action: app::InputAction::SessionBatchExportSetKeyword,
            });
        }
        KeyCode::Char('P') => {
            let mut projects: Vec<String> = state
                .items
                .iter()
                .map(|i| i.project.clone())
                .filter(|s| !s.is_empty())
                .collect();
            projects.sort();
            projects.dedup();
            state.project_filter = cycle_optional_string(&state.project_filter, &projects);
            state.cursor = 0;
        }
        KeyCode::Char('M') => {
            let mut models: Vec<String> = state
                .items
                .iter()
                .map(|i| i.model.clone())
                .filter(|s| !s.is_empty())
                .collect();
            models.sort();
            models.dedup();
            state.model_filter = cycle_optional_string(&state.model_filter, &models);
            state.cursor = 0;
        }
        KeyCode::Char('S') => {
            let mut sources: Vec<String> = state
                .items
                .iter()
                .filter_map(|i| i.source.clone())
                .filter(|s| !s.is_empty())
                .collect();
            sources.sort();
            sources.dedup();
            state.source_filter = cycle_optional_string(&state.source_filter, &sources);
            state.cursor = 0;
        }
        KeyCode::Char('h') => {
            state.hide_empty = !state.hide_empty;
            state.cursor = 0;
        }
        KeyCode::Char('o') => {
            state.sort_order = match state.sort_order {
                SessionExportSortOrder::Asc => SessionExportSortOrder::Desc,
                SessionExportSortOrder::Desc => SessionExportSortOrder::Asc,
            };
        }
        KeyCode::Char('f') => {
            state.role_filter = cycle_role_filter(state.role_filter);
        }
        KeyCode::Char('m') => state.include_metadata = !state.include_metadata,
        KeyCode::Char('t') => state.include_thinking = !state.include_thinking,
        KeyCode::Char('w') => state.include_tools = !state.include_tools,
        KeyCode::Char('b') => state.only_active = !state.only_active,
        KeyCode::Char('n') => {
            let current = state
                .recent_turns
                .map(|n| n.to_string())
                .unwrap_or_default();
            app.modal = Some(app::Modal::Input {
                title: "Per-session latest N turns limit (empty/0 = all)".to_string(),
                value: current,
                cursor: usize::MAX,
                is_secret: false,
                action: app::InputAction::SessionBatchExportSetRecentTurns,
            });
        }
        KeyCode::Enter | KeyCode::Char('s') => {
            let selected_count = state
                .items
                .iter()
                .filter(|i| state.selected_uids.contains(&i.uid))
                .count();
            if selected_count == 0 {
                app.set_toast("Select at least one session to export", true);
                return None;
            }
            let base_dir = app.last_session_export_dir.clone().unwrap_or_else(|| {
                app.home_dir
                    .join(format!("{}-sessions-export", state.tool.slug()))
            });
            app.modal = Some(app::Modal::Input {
                title: format!("Batch export {selected_count} sessions to directory"),
                value: base_dir.to_string_lossy().to_string(),
                cursor: usize::MAX,
                is_secret: false,
                action: app::InputAction::SessionBatchExportWriteDir,
            });
        }
        _ => {}
    }
    None
}

pub(super) fn select_recent_batch_sessions(
    state: &mut app::TuiSessionBatchExportState,
    count: usize,
) {
    let uids: Vec<String> = state
        .filtered_items()
        .into_iter()
        .take(count)
        .map(|i| i.uid.clone())
        .collect();
    state.selected_uids = uids.into_iter().collect();
}

pub(super) fn execute_single_export_write(
    app: &mut app::App,
    raw_path: &str,
) -> anyhow::Result<()> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        anyhow::bail!("Output file path cannot be empty");
    }
    let Some(ref state) = app.session_export else {
        anyhow::bail!("No session loaded for export");
    };
    let opts = state.render_options();
    if state.session.resolve_export_messages(&opts).is_empty() {
        anyhow::bail!("No messages selected for export");
    }
    let markdown = session_export::render_session_markdown(&state.session, &opts);
    let mut path = session_export::expand_output_path(&app.home_dir, trimmed);
    if path.is_dir() {
        path = path.join(session_export::suggest_session_filename(&state.session));
    } else if path.extension().is_none() {
        path.set_extension("md");
    }
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("create directory {}", parent.display()))?;
        app.last_session_export_dir = Some(parent.to_path_buf());
    }
    std::fs::write(&path, markdown.as_bytes())
        .with_context(|| format!("write {}", path.display()))?;
    let origin = state.origin_screen;
    app.screen = origin;
    app.set_toast(format!("Exported to {}", path.display()), false);
    Ok(())
}

pub(super) fn execute_batch_export_write(app: &mut app::App, raw_dir: &str) -> anyhow::Result<()> {
    let trimmed = raw_dir.trim();
    if trimmed.is_empty() {
        anyhow::bail!("Output directory cannot be empty");
    }
    let Some(ref state) = app.session_batch_export else {
        anyhow::bail!("No batch session export active");
    };
    let targets: Vec<BatchSessionExportTarget> = state
        .items
        .iter()
        .filter(|i| state.selected_uids.contains(&i.uid))
        .map(|i| BatchSessionExportTarget {
            key: i.key.clone(),
            source: i.source.clone(),
            title_override: (!i.title.trim().is_empty()).then(|| i.title.clone()),
        })
        .collect();
    if targets.is_empty() {
        anyhow::bail!("No sessions selected for export");
    }
    let request = BatchSessionExportRequest {
        tool: state.tool,
        targets,
        output_dir: trimmed.to_string(),
        options: SessionExportOptions {
            selected_indices: None,
            sort_order: state.sort_order,
            include_metadata: state.include_metadata,
            include_thinking: state.include_thinking,
            include_tools: state.include_tools,
            include_timestamps: state.include_timestamps,
            only_active: state.only_active,
            roles: state.role_filter.map(|r| vec![r]),
            keyword: None,
            recent_turns: state.recent_turns,
            recent_messages: None,
        },
    };
    let res = session_export::batch_export_sessions_for_home(&app.home_dir, &request)
        .map_err(anyhow::Error::msg)?;
    app.last_session_export_dir = Some(PathBuf::from(&res.output_dir));
    let origin = state.origin_screen;
    app.screen = origin;
    if res.failed_count > 0 {
        app.set_toast(
            format!(
                "Exported {} sessions ({} failed) to {}",
                res.exported_count, res.failed_count, res.output_dir
            ),
            true,
        );
    } else {
        app.set_toast(
            format!(
                "Exported {} sessions to {}",
                res.exported_count, res.output_dir
            ),
            false,
        );
    }
    Ok(())
}
