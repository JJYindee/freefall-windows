//! Central OS-neutral state tying all 7 Windows GUI features together.

use freefall_client_core::protocol::Mode;

use super::history::HistoryStore;
use super::mcp::McpStore;
use super::models::{self, ModelPreset};
use super::policy::{RiskVerdict, RunState, SafetyPolicy};
use super::routines::RoutineStore;
use super::usage::UsageMeter;

/// Bounding rectangle drawn by the transparent click-through overlay window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayBox {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub label: String,
}

/// Default global hotkey on Windows (`Alt+Space` avoids Thai/English `Ctrl+Space`).
pub const DEFAULT_HOTKEY: &str = "Alt+Space";

#[derive(Debug, Clone)]
pub struct GuiState {
    pub mode: Mode,
    pub private_app: Option<String>,
    pub model: ModelPreset,
    pub hotkey: String,
    pub run_state: RunState,
    pub overlay: Option<OverlayBox>,
    pub history: HistoryStore,
    pub routines: RoutineStore,
    pub usage: UsageMeter,
    pub policy: SafetyPolicy,
    pub mcp: McpStore,
}

impl Default for GuiState {
    fn default() -> Self {
        GuiState {
            mode: Mode::DryRun,
            private_app: None,
            model: models::GEMINI_FLASH_DEFAULT,
            hotkey: DEFAULT_HOTKEY.into(),
            run_state: RunState::Idle,
            overlay: None,
            history: HistoryStore::default(),
            routines: RoutineStore::default(),
            usage: UsageMeter::default(),
            policy: SafetyPolicy::default(),
            mcp: McpStore::default(),
        }
    }
}

impl GuiState {
    pub fn set_model(&mut self, spec_or_id: &str) {
        self.model = models::find_preset(spec_or_id);
    }

    pub fn check_command(&self, prompt: &str) -> RiskVerdict {
        self.policy
            .evaluate(self.mode, self.private_app.as_deref(), prompt)
    }

    pub fn toggle_pause(&mut self) {
        self.run_state = match self.run_state {
            RunState::Running => RunState::Paused,
            RunState::Paused => RunState::Running,
            other => other,
        };
    }

    pub fn show_overlay(&mut self, x: i32, y: i32, width: i32, height: i32, label: impl Into<String>) {
        self.overlay = Some(OverlayBox {
            x,
            y,
            width,
            height,
            label: label.into(),
        });
    }

    pub fn clear_overlay(&mut self) {
        self.overlay = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_uses_alt_space_and_gemini_flash() {
        let mut s = GuiState::default();
        assert_eq!(s.hotkey, "Alt+Space");
        assert_eq!(s.model.spec, "gemini:gemini-2.5-flash");
        assert_eq!(s.mode, Mode::DryRun);
        s.run_state = RunState::Running;
        s.toggle_pause();
        assert_eq!(s.run_state, RunState::Paused);
        s.show_overlay(10, 20, 100, 40, "ปุ่ม Save");
        assert_eq!(s.overlay.as_ref().unwrap().label, "ปุ่ม Save");
        s.clear_overlay();
        assert!(s.overlay.is_none());
    }
}
