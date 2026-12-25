use super::*;

pub(super) fn handle_omp_sessions_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Down => app.omp_sessions_index = app.omp_sessions_index.saturating_add(1),
        KeyCode::Up => app.omp_sessions_index = app.omp_sessions_index.saturating_sub(1),
        KeyCode::Char('r') => refresh_omp_sessions(app),
        KeyCode::Enter | KeyCode::Char('v') => {
            if let Some(session) = app.omp_sessions.get(app.omp_sessions_index) {
                return Some(Action::ViewOmpSession {
                    path: session.path.clone(),
                });
            }
        }
        KeyCode::Char('e') => {
            if let Some(session) = app.omp_sessions.get(app.omp_sessions_index).cloned() {
                keys_session_export::open_single_session_export(
                    app,
                    droidgear_core::session_export::SessionExportTool::Omp,
                    &session.path,
                    None,
                    Some(&session.title),
                );
            }
        }
        KeyCode::Char('E') => {
            keys_session_export::open_batch_session_export(
                app,
                droidgear_core::session_export::SessionExportTool::Omp,
            );
        }
        KeyCode::Char('d') => {
            if let Some(session) = app.omp_sessions.get(app.omp_sessions_index) {
                app.modal = Some(app::Modal::Confirm {
                    message: format!("Delete OMP session '{}'?", session.title),
                    action: app::ConfirmAction::OmpSessionDelete {
                        path: session.path.clone(),
                    },
                });
            }
        }
        _ => {}
    }
    None
}
