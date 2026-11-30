use super::*;

pub(super) fn handle_hermes_sessions_key(app: &mut app::App, code: KeyCode) -> Option<Action> {
    match code {
        KeyCode::Esc | KeyCode::Char('q') => app.go_back(),
        KeyCode::Down => app.hermes_sessions_index = app.hermes_sessions_index.saturating_add(1),
        KeyCode::Up => app.hermes_sessions_index = app.hermes_sessions_index.saturating_sub(1),
        KeyCode::Char('r') => refresh_hermes_sessions(app),
        KeyCode::Enter | KeyCode::Char('v') => {
            if let Some(session) = app.hermes_sessions.get(app.hermes_sessions_index) {
                // Read-only surface: `hermes sessions` owns deletion.
                return Some(Action::ViewHermesSession {
                    id: session.id.clone(),
                });
            }
        }
        _ => {}
    }
    None
}
