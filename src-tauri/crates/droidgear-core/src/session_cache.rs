//! Shared file-fingerprint & bounded LRU cache primitives for session readers.
//!
//! Every session harness (Droid, Codex, Hermes, Pi, OMP, DSH, MiniMax, Antigravity)
//! stores immutable or append-only logs on disk. Caching parsed summaries and
//! details keyed by `(path, len, mtime)` avoids re-reading unchanged files on
//! list refreshes and makes switching back to visited sessions instantaneous.

use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

/// Generic paginated slice returned by `list_*_sessions_page` commands so UI
/// sidebars paint the newest sessions immediately instead of waiting for a full
/// directory scan and parse.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionListPage<T> {
    pub items: Vec<T>,
    pub total: u32,
    pub next_offset: u32,
    pub has_more: bool,
}

/// Lightweight file modification time in milliseconds since UNIX epoch.
pub fn file_modified_at_ms(path: &Path) -> f64 {
    fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0)
}

/// Lightweight metadata fingerprint for invalidating cached file parses.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileFingerprint {
    pub len: u64,
    pub mtime_nanos: u128,
}

/// Capture `(len, mtime_nanos)` for a file path; returns `None` if unreadable.
pub fn file_fingerprint(path: &Path) -> Option<FileFingerprint> {
    let meta = fs::metadata(path).ok()?;
    let mtime_nanos = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    Some(FileFingerprint {
        len: meta.len(),
        mtime_nanos,
    })
}

/// Fingerprint pair for a SQLite WAL database (`db` and its `-wal` sidecar).
pub fn sqlite_db_fingerprint(db_path: &Path) -> (Option<FileFingerprint>, Option<FileFingerprint>) {
    let wal_path = PathBuf::from(format!("{}-wal", db_path.to_string_lossy()));
    (file_fingerprint(db_path), file_fingerprint(&wal_path))
}

/// Thread-safe bounded LRU cache keyed by an arbitrary equality key `K`.
pub struct BoundedLru<K, V> {
    capacity: usize,
    entries: Mutex<VecDeque<(K, V)>>,
}

impl<K: Eq + Clone, V: Clone> BoundedLru<K, V> {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            entries: Mutex::new(VecDeque::with_capacity(capacity.max(1))),
        }
    }

    pub fn get(&self, key: &K) -> Option<V> {
        let mut guard = self.entries.lock().ok()?;
        let pos = guard.iter().position(|(k, _)| k == key)?;
        let (k, v) = guard.remove(pos)?;
        let cloned = v.clone();
        guard.push_back((k, v));
        Some(cloned)
    }

    pub fn insert(&self, key: K, value: V) {
        let Ok(mut guard) = self.entries.lock() else {
            return;
        };
        if let Some(pos) = guard.iter().position(|(k, _)| k == &key) {
            guard.remove(pos);
        } else if guard.len() >= self.capacity {
            guard.pop_front();
        }
        guard.push_back((key, value));
    }

    /// Look up `key`; on miss, compute via `loader` (without holding the lock)
    /// and store successful results.
    pub fn get_or_try_insert_with<E, F>(&self, key: K, loader: F) -> Result<V, E>
    where
        F: FnOnce() -> Result<V, E>,
    {
        if let Some(hit) = self.get(&key) {
            return Ok(hit);
        }
        let value = loader()?;
        self.insert(key, value.clone());
        Ok(value)
    }

    /// Remove all entries matching `predicate` (useful for explicit invalidation
    /// on delete or in-place mutation).
    pub fn invalidate_where<P>(&self, mut predicate: P)
    where
        P: FnMut(&K) -> bool,
    {
        if let Ok(mut guard) = self.entries.lock() {
            guard.retain(|(k, _)| !predicate(k));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tempfile::TempDir;

    #[test]
    fn bounded_lru_caches_evicts_and_invalidates() {
        let cache: BoundedLru<String, u32> = BoundedLru::new(2);
        let calls = AtomicUsize::new(0);

        let v1 = cache
            .get_or_try_insert_with::<&str, _>("a".to_string(), || {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(1)
            })
            .unwrap();
        assert_eq!(v1, 1);
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        // Second lookup hits cache.
        let v1_again = cache
            .get_or_try_insert_with::<&str, _>("a".to_string(), || {
                calls.fetch_add(1, Ordering::SeqCst);
                Ok(99)
            })
            .unwrap();
        assert_eq!(v1_again, 1);
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        // Inserting b then c evicts b (since a was just touched) or a? a was touched, so b is older after a? No: order is [a], insert b -> [a, b], touch a -> [b, a], insert c -> evicts b!
        cache.insert("b".to_string(), 2);
        assert_eq!(cache.get(&"a".to_string()), Some(1));
        cache.insert("c".to_string(), 3);
        assert_eq!(cache.get(&"b".to_string()), None);
        assert_eq!(cache.get(&"a".to_string()), Some(1));
        assert_eq!(cache.get(&"c".to_string()), Some(3));

        cache.invalidate_where(|k| k == "a");
        assert_eq!(cache.get(&"a".to_string()), None);
    }

    #[test]
    fn file_fingerprint_changes_when_file_updates() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("sample.jsonl");
        fs::write(&path, "line1\n").unwrap();
        let fp1 = file_fingerprint(&path).unwrap();

        fs::write(&path, "line1\nline2\n").unwrap();
        let fp2 = file_fingerprint(&path).unwrap();
        assert_ne!(fp1, fp2);
    }
}
