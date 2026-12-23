//! Native Win32 GUI entry point (`#[cfg(windows)]`).
//!
//! Uses only the already-pinned `windows = "=0.62.2"` crate:
//! - `hotkey`: global `Alt+Space` via `RegisterHotKey`
//! - `tray`: `Shell_NotifyIconW` system tray icon
//! - `overlay`: transparent click-through highlight window
//! - `window`: main Freefall control panel

pub mod hotkey;
pub mod overlay;
pub mod tray;
pub mod window;

use freefall_client_core::runner::Args;

use crate::gui;
use crate::gui::state::GuiState;

/// Loads persisted GUI state from `~/.freefall/` and starts the Win32 GUI loop.
pub fn run_gui(a: &Args) -> Result<(), String> {
    super::init()?;
    let mut state = GuiState::default();
    state.mode = a.mode;
    state.private_app = a.private.clone();
    if let Some(dir) = gui::data_dir() {
        state.history = gui::history::HistoryStore::load(&dir.join(gui::history::FILE));
        state.routines = gui::routines::RoutineStore::load(&dir.join(gui::routines::FILE));
        state.mcp = gui::mcp::McpStore::load(&dir.join(gui::mcp::FILE));
    }
    window::run_event_loop(state)
}
