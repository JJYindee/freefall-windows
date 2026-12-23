//! OS-neutral state and persistence for the Freefall Windows Rust Native GUI.
//!
//! Zero Win32 calls live here so every feature (Gemini model switcher,
//! history & memory, routines, token/cost meter, balanced safety policy,
//! and MCP connector toggles) is compiled and unit-tested on any OS.

pub mod history;
pub mod mcp;
pub mod models;
pub mod policy;
pub mod routines;
pub mod state;
pub mod usage;

use std::path::{Path, PathBuf};

/// The user's Freefall data directory (`~/.freefall`), preferring
/// `USERPROFILE` on Windows (matching `freefall_client_core::consent`).
pub fn data_dir() -> Option<PathBuf> {
    let order = if cfg!(windows) {
        ["USERPROFILE", "HOME"]
    } else {
        ["HOME", "USERPROFILE"]
    };
    let home = order
        .iter()
        .find_map(|name| std::env::var_os(name).filter(|h| !h.is_empty()))?;
    Some(Path::new(&home).join(".freefall"))
}
