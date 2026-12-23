//! Command history and persistent user memory for the Windows GUI.

use std::path::Path;

use serde::{Deserialize, Serialize};

pub const FILE: &str = "gui-history.json";
pub const MAX_ENTRIES: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub text: String,
    pub mode: String,
    pub private_app: Option<String>,
    pub model_spec: String,
    pub timestamp_epoch_s: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserMemory {
    /// Preferred reply / voice language ISO code (default: `"th"`).
    pub language: String,
    /// Optional default workspace/folder hint.
    pub preferred_folder: Option<String>,
}

impl Default for UserMemory {
    fn default() -> Self {
        UserMemory {
            language: "th".into(),
            preferred_folder: None,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HistoryStore {
    pub entries: Vec<HistoryEntry>,
    pub memory: UserMemory,
}

impl HistoryStore {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("serialize history: {e}"))?;
        std::fs::write(path, json)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))
    }

    /// Adds a new entry at the front (most recent first) and trims past `MAX_ENTRIES`.
    pub fn push(&mut self, entry: HistoryEntry) {
        if entry.text.trim().is_empty() {
            return;
        }
        self.entries.insert(0, entry);
        if self.entries.len() > MAX_ENTRIES {
            self.entries.truncate(MAX_ENTRIES);
        }
    }

    /// Case-insensitive substring search across command text and private app.
    pub fn search(&self, query: &str) -> Vec<&HistoryEntry> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return self.entries.iter().collect();
        }
        self.entries
            .iter()
            .filter(|e| {
                e.text.to_lowercase().contains(&q)
                    || e.private_app
                        .as_deref()
                        .is_some_and(|app| app.to_lowercase().contains(&q))
            })
            .collect()
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(text: &str, app: Option<&str>) -> HistoryEntry {
        HistoryEntry {
            text: text.into(),
            mode: "dry-run".into(),
            private_app: app.map(String::from),
            model_spec: "gemini:gemini-2.5-flash".into(),
            timestamp_epoch_s: 1,
        }
    }

    #[test]
    fn push_search_trim_and_roundtrip() {
        let mut store = HistoryStore::default();
        assert_eq!(store.memory.language, "th");
        for i in 0..(MAX_ENTRIES + 10) {
            store.push(entry(&format!("cmd {i}"), (i % 2 == 0).then_some("notepad")));
        }
        assert_eq!(store.entries.len(), MAX_ENTRIES);
        assert_eq!(store.entries[0].text, format!("cmd {}", MAX_ENTRIES + 9));
        assert_eq!(store.search("cmd 209").len(), 1);
        assert!(store.search("NOTEPAD").len() >= 90);

        let dir = std::env::temp_dir().join(format!("ff-hist-{}", std::process::id()));
        let path = dir.join(FILE);
        store.save(&path).unwrap();
        let loaded = HistoryStore::load(&path);
        assert_eq!(loaded.entries.len(), MAX_ENTRIES);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
