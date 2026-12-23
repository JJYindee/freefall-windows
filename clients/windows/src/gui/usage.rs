//! Live token and estimated API cost meter for the Windows GUI.

use serde::{Deserialize, Serialize};

use super::models::{self, ModelPreset};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageMeter {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub estimated_micro_usd: u64,
    pub request_count: u64,
}

impl UsageMeter {
    pub fn record(&mut self, preset: ModelPreset, prompt_tokens: u64, completion_tokens: u64) {
        self.prompt_tokens = self.prompt_tokens.saturating_add(prompt_tokens);
        self.completion_tokens = self.completion_tokens.saturating_add(completion_tokens);
        self.estimated_micro_usd = self
            .estimated_micro_usd
            .saturating_add(models::estimate_micro_usd(preset, prompt_tokens, completion_tokens));
        self.request_count = self.request_count.saturating_add(1);
    }

    pub fn total_tokens(&self) -> u64 {
        self.prompt_tokens.saturating_add(self.completion_tokens)
    }

    /// Compact header badge text, e.g. `"12.4k tokens · ~$0.004"`.
    pub fn format_badge(&self) -> String {
        let total = self.total_tokens();
        let tok_str = if total >= 1_000 {
            format!("{:.1}k", total as f64 / 1000.0)
        } else {
            total.to_string()
        };
        let usd = self.estimated_micro_usd as f64 / 1_000_000.0;
        format!("{tok_str} tokens · ~${usd:.4}")
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::models::GEMINI_FLASH_DEFAULT;

    #[test]
    fn records_usage_and_formats_badge() {
        let mut meter = UsageMeter::default();
        meter.record(GEMINI_FLASH_DEFAULT, 10_000, 2_400);
        assert_eq!(meter.total_tokens(), 12_400);
        assert_eq!(meter.request_count, 1);
        let badge = meter.format_badge();
        assert!(badge.contains("12.4k tokens"), "{badge}");
        assert!(badge.contains("~$0.00"), "{badge}");
        meter.reset();
        assert_eq!(meter.total_tokens(), 0);
    }
}
