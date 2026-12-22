//! Favorite coding agents persistence (`~/.droidgear/settings.json`).
//!
//! Shared between the Tauri GUI and `droidgear-tui` so pinned coding agents
//! stay synchronized in user-defined (FIFO) addition order.

use std::collections::HashSet;
use std::path::Path;

use crate::paths;

const FAVORITE_AGENTS_KEY: &str = "favoriteAgents";

/// Canonical coding agent identifiers in their default sidebar order.
pub const KNOWN_CODING_AGENTS: &[&str] = &[
    "droid",
    "opencode",
    "codex",
    "claude",
    "openclaw",
    "hermes",
    "pi",
    "omp",
    "copilot",
    "dsh",
    "minimax",
    "antigravity",
];

/// Returns `true` if `id` matches a known coding agent identifier.
pub fn is_known_coding_agent(id: &str) -> bool {
    KNOWN_CODING_AGENTS.contains(&id)
}

/// Normalizes favorite coding agent IDs:
/// trims whitespace, lowercases, filters out unknown IDs, and deduplicates
/// while preserving first-seen (FIFO) order.
pub fn normalize_favorite_agents(favorites: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut normalized = Vec::new();
    for item in favorites {
        let candidate = item.trim().to_ascii_lowercase();
        if is_known_coding_agent(&candidate) && seen.insert(candidate.clone()) {
            normalized.push(candidate);
        }
    }
    normalized
}

/// Loads favorite coding agents for a given home directory.
pub fn get_favorite_agents_for_home(home_dir: &Path) -> Result<Vec<String>, String> {
    let settings_path = paths::get_droidgear_settings_path_for_home(home_dir);
    let settings = paths::read_droidgear_settings_from_path_internal(&settings_path)?;
    let raw = settings
        .get(FAVORITE_AGENTS_KEY)
        .and_then(|value| value.as_array())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(String::from))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    Ok(normalize_favorite_agents(raw))
}

/// Loads favorite coding agents from `~/.droidgear/settings.json`.
pub fn get_favorite_agents() -> Result<Vec<String>, String> {
    let home = paths::get_home_dir()?;
    get_favorite_agents_for_home(&home)
}

/// Saves favorite coding agents for a given home directory, preserving all
/// other keys in `~/.droidgear/settings.json`.
pub fn save_favorite_agents_for_home(
    home_dir: &Path,
    favorites: Vec<String>,
) -> Result<(), String> {
    let normalized = normalize_favorite_agents(favorites);
    let settings_path = paths::get_droidgear_settings_path_for_home(home_dir);
    let mut settings = paths::read_droidgear_settings_from_path_internal(&settings_path)?;

    let obj = settings
        .as_object_mut()
        .ok_or_else(|| "Invalid settings format".to_string())?;

    if normalized.is_empty() {
        obj.remove(FAVORITE_AGENTS_KEY);
    } else {
        obj.insert(
            FAVORITE_AGENTS_KEY.to_string(),
            serde_json::json!(normalized),
        );
    }

    paths::write_droidgear_settings_to_path_internal(&settings_path, &settings)
}

/// Saves favorite coding agents to `~/.droidgear/settings.json`.
pub fn save_favorite_agents(favorites: Vec<String>) -> Result<(), String> {
    let home = paths::get_home_dir()?;
    save_favorite_agents_for_home(&home, favorites)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn missing_settings_returns_empty_favorites() {
        let temp = TempDir::new().unwrap();
        let favorites = get_favorite_agents_for_home(temp.path()).unwrap();
        assert!(favorites.is_empty());
    }

    #[test]
    fn save_and_load_preserves_fifo_order() {
        let temp = TempDir::new().unwrap();
        let home = temp.path();

        save_favorite_agents_for_home(
            home,
            vec![
                "antigravity".to_string(),
                "claude".to_string(),
                "droid".to_string(),
            ],
        )
        .unwrap();

        let loaded = get_favorite_agents_for_home(home).unwrap();
        assert_eq!(loaded, vec!["antigravity", "claude", "droid"]);
    }

    #[test]
    fn normalize_filters_unknown_trims_and_deduplicates() {
        let normalized = normalize_favorite_agents(vec![
            " Claude ".to_string(),
            "not-an-agent".to_string(),
            "MINIMAX".to_string(),
            "claude".to_string(),
            "".to_string(),
            "pi".to_string(),
        ]);
        assert_eq!(normalized, vec!["claude", "minimax", "pi"]);
    }

    #[test]
    fn clearing_favorites_removes_key_and_preserves_other_settings() {
        let temp = TempDir::new().unwrap();
        let home = temp.path();

        paths::save_config_path_for_home(home, "claude", "/tmp/custom-claude").unwrap();
        save_favorite_agents_for_home(home, vec!["dsh".to_string(), "omp".to_string()]).unwrap();
        assert_eq!(
            get_favorite_agents_for_home(home).unwrap(),
            vec!["dsh", "omp"]
        );

        save_favorite_agents_for_home(home, Vec::new()).unwrap();
        assert!(get_favorite_agents_for_home(home).unwrap().is_empty());

        let settings_path = paths::get_droidgear_settings_path_for_home(home);
        let raw = paths::read_droidgear_settings_from_path_internal(&settings_path).unwrap();
        assert!(raw.get("favoriteAgents").is_none());
        assert_eq!(
            paths::load_config_paths_for_home(home).claude.as_deref(),
            Some("/tmp/custom-claude")
        );
    }
}
