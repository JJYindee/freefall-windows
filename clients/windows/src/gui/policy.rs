//! Balanced safety policy: Approve/Deny classification, Pause state machine,
//! and configurable App Blocklist for the Windows GUI.

use freefall_client_core::protocol::Mode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunState {
    Idle,
    Running,
    Paused,
    AwaitingApproval,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RiskVerdict {
    Safe,
    NeedsApproval { reason: String },
    Blocked { reason: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SafetyPolicy {
    pub app_blocklist: Vec<String>,
    pub ask_before_drive: bool,
}

impl Default for SafetyPolicy {
    fn default() -> Self {
        SafetyPolicy {
            app_blocklist: vec![
                "1password".into(),
                "bitwarden".into(),
                "keepass".into(),
                "keepassxc".into(),
                "dashlane".into(),
                "lastpass".into(),
                "protonpass".into(),
                "credentialuibroker".into(),
            ],
            ask_before_drive: true,
        }
    }
}

const RISKY_KEYWORDS: &[&str] = &[
    "delete",
    "remove",
    "rm ",
    "del ",
    "format",
    "shutdown",
    "restart",
    "transfer",
    "payment",
    "send email",
    "ลบ",
    "ฟอร์แมต",
    "โอนเงิน",
    "จ่ายเงิน",
    "ส่งอีเมล",
    "ปิดเครื่อง",
];

impl SafetyPolicy {
    /// Checks whether `target_app` is blocked (case-insensitive executable match).
    pub fn is_app_blocked(&self, target_app: &str) -> bool {
        let name = target_app
            .trim()
            .trim_end_matches(".exe")
            .to_ascii_lowercase();
        self.app_blocklist
            .iter()
            .any(|b| b.trim().trim_end_matches(".exe").to_ascii_lowercase() == name)
    }

    pub fn add_blocked_app(&mut self, app: &str) {
        let cleaned = app.trim().to_ascii_lowercase();
        if !cleaned.is_empty() && !self.is_app_blocked(&cleaned) {
            self.app_blocklist.push(cleaned);
        }
    }

    pub fn remove_blocked_app(&mut self, app: &str) -> bool {
        let before = self.app_blocklist.len();
        let target = app.trim().to_ascii_lowercase();
        self.app_blocklist.retain(|b| b.to_ascii_lowercase() != target);
        self.app_blocklist.len() != before
    }

    /// Evaluates a command under balanced safety rules.
    pub fn evaluate(&self, mode: Mode, private_app: Option<&str>, prompt: &str) -> RiskVerdict {
        if let Some(app) = private_app
            && self.is_app_blocked(app)
        {
            return RiskVerdict::Blocked {
                reason: format!("{app} is on the Windows GUI blocklist"),
            };
        }
        let lower = prompt.to_lowercase();
        if let Some(kw) = RISKY_KEYWORDS.iter().find(|&&kw| lower.contains(kw)) {
            return RiskVerdict::NeedsApproval {
                reason: format!("command mentions sensitive action: \"{kw}\""),
            };
        }
        if mode == Mode::Drive && self.ask_before_drive {
            return RiskVerdict::NeedsApproval {
                reason: "Drive mode controls your real mouse and keyboard".into(),
            };
        }
        RiskVerdict::Safe
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_policy_blocks_vaults_and_flags_risky_commands() {
        let policy = SafetyPolicy::default();
        assert!(matches!(
            policy.evaluate(Mode::Background, Some("Bitwarden.exe"), "read"),
            RiskVerdict::Blocked { .. }
        ));
        assert!(matches!(
            policy.evaluate(Mode::DryRun, None, "ช่วยลบไฟล์ใน Downloads"),
            RiskVerdict::NeedsApproval { .. }
        ));
        assert!(matches!(
            policy.evaluate(Mode::Drive, None, "scroll down"),
            RiskVerdict::NeedsApproval { .. }
        ));
        assert_eq!(
            policy.evaluate(Mode::DryRun, Some("notepad"), "สรุปข้อความ"),
            RiskVerdict::Safe
        );
    }
}
