//! Shared model registry matching rules for Rust consumers (Pi, Dsh, imports).
//!
//! Mirrors `findModelByIdOrAlias` in `src/lib/model-registry.ts`.

/// Provider deployment/channel tags appended to a model ID that do NOT change
/// model weights or capabilities (e.g. Ark `deepseek-v4-1-flash-economy`).
/// Only this fixed allowlist may be stripped.
const DEPLOYMENT_SUFFIX_TOKENS: &[&str] = &["economy", "ga"];

/// Match Ark-style date snapshot segments (`YYMMDD` or `YYYYMMDD`, e.g. `261214`)
/// with strict month/day bounds so numeric model tokens are never stripped.
fn is_date_version_token(token: &str) -> bool {
    if token.len() != 6 && token.len() != 8 {
        return false;
    }
    if !token.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let month: u32 = token[token.len() - 4..token.len() - 2].parse().unwrap_or(0);
    let day: u32 = token[token.len() - 2..].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

/// Build deterministic fallback candidates by peeling trailing deployment tags
/// and date snapshots, ordered from longest (closest to the original id) to
/// shortest.
pub(crate) fn registry_match_candidates(id: &str) -> Vec<String> {
    let mut parts: Vec<&str> = id.split('-').collect();
    let mut candidates = vec![id.to_string()];
    while parts.len() > 1 {
        let Some(last) = parts.last() else { break };
        if !DEPLOYMENT_SUFFIX_TOKENS.contains(last) && !is_date_version_token(last) {
            break;
        }
        parts.pop();
        let candidate = parts.join("-");
        if !candidate.is_empty() {
            candidates.push(candidate);
        }
    }
    candidates
}

/// Find a model in the registry: exact id/alias first, then peeled deployment
/// suffix / date snapshot bases (longest base first).
pub(crate) fn find_registry_entry<'a, T, F>(
    models: &'a [T],
    id: &str,
    matches_id_or_alias: F,
) -> Option<&'a T>
where
    F: Fn(&T, &str) -> bool,
{
    if id.is_empty() {
        return None;
    }
    registry_match_candidates(id)
        .into_iter()
        .find_map(|candidate| {
            models
                .iter()
                .find(|entry| matches_id_or_alias(entry, &candidate))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peels_only_allowlisted_tags_and_valid_dates() {
        assert_eq!(
            registry_match_candidates("deepseek-v4-1-flash-economy-261214"),
            vec![
                "deepseek-v4-1-flash-economy-261214",
                "deepseek-v4-1-flash-economy",
                "deepseek-v4-1-flash",
            ]
        );
        assert_eq!(
            registry_match_candidates("deepseek-v4-flash-ga-260731"),
            vec![
                "deepseek-v4-flash-ga-260731",
                "deepseek-v4-flash-ga",
                "deepseek-v4-flash",
            ]
        );
        // Non-allowlisted capability tokens and invalid dates stop peeling.
        assert_eq!(
            registry_match_candidates("deepseek-v4-flash-turbo-991399"),
            vec!["deepseek-v4-flash-turbo-991399"]
        );
        assert_eq!(
            registry_match_candidates("qwen4-35b-a3b"),
            vec!["qwen4-35b-a3b"]
        );
    }
}
