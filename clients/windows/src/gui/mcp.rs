//! MCP server configuration toggles for the Windows GUI (`freefall mcp`).

use std::path::Path;

use serde::{Deserialize, Serialize};

pub const FILE: &str = "mcp-gui.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServerEntry {
    pub name: String,
    pub command: String,
    pub enabled: bool,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpStore {
    pub servers: Vec<McpServerEntry>,
}

impl Default for McpStore {
    fn default() -> Self {
        McpStore {
            servers: vec![
                McpServerEntry {
                    name: "filesystem".into(),
                    command: "freefall mcp".into(),
                    enabled: false,
                    description: "Built-in Freefall MCP bridge (local tools).".into(),
                },
            ],
        }
    }
}

impl McpStore {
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
            .map_err(|e| format!("serialize mcp config: {e}"))?;
        std::fs::write(path, json)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))
    }

    pub fn toggle(&mut self, name: &str) -> Option<bool> {
        let entry = self.servers.iter_mut().find(|s| s.name == name)?;
        entry.enabled = !entry.enabled;
        Some(entry.enabled)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggle_and_roundtrip() {
        let mut store = McpStore::default();
        assert_eq!(store.toggle("filesystem"), Some(true));
        assert_eq!(store.toggle("missing"), None);
        let dir = std::env::temp_dir().join(format!("ff-mcp-{}", std::process::id()));
        let path = dir.join(FILE);
        store.save(&path).unwrap();
        let loaded = McpStore::load(&path);
        assert!(loaded.servers[0].enabled);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
