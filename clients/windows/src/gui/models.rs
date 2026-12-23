//! Gemini model presets and pricing estimates for the Windows GUI switcher.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelPreset {
    pub id: &'static str,
    pub spec: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// Approximate USD per 1M input tokens.
    pub input_usd_per_m: u32,
    /// Approximate USD per 1M output tokens (in hundredths of a cent: multiply by 1e-4).
    pub input_micro_usd_per_k: u64,
    pub output_micro_usd_per_k: u64,
}

pub const GEMINI_FLASH_DEFAULT: ModelPreset = ModelPreset {
    id: "gemini-2.5-flash",
    spec: "gemini:gemini-2.5-flash",
    label: "Gemini 2.5 Flash (Default)",
    description: "Fast & low-cost planner for everyday Windows tasks.",
    input_usd_per_m: 0,
    input_micro_usd_per_k: 150,  // $0.15 / 1M
    output_micro_usd_per_k: 600, // $0.60 / 1M
};

pub const GEMINI_COMPUTER_USE: ModelPreset = ModelPreset {
    id: "gemini-4-neon",
    spec: "gemini-computer-use:gemini-4-neon",
    label: "Gemini Computer Use",
    description: "Native desktop coordinate grounding (0-999 grid).",
    input_usd_per_m: 0,
    input_micro_usd_per_k: 1250,  // $1.25 / 1M (estimate)
    output_micro_usd_per_k: 5000, // $5.00 / 1M (estimate)
};

pub const GEMINI_LIVE: ModelPreset = ModelPreset {
    id: "gemini-live-1",
    spec: "gemini-live:gemini-live-1",
    label: "Gemini Live",
    description: "Real-time voice + screen streaming session.",
    input_usd_per_m: 0,
    input_micro_usd_per_k: 1000,  // $1.00 / 1M (estimate)
    output_micro_usd_per_k: 4000, // $4.00 / 1M (estimate)
};

pub const PRESETS: &[ModelPreset] = &[
    GEMINI_FLASH_DEFAULT,
    GEMINI_COMPUTER_USE,
    GEMINI_LIVE,
];

/// Returns the preset matching `spec` or `id`, falling back to the default.
pub fn find_preset(spec_or_id: &str) -> ModelPreset {
    PRESETS
        .iter()
        .copied()
        .find(|p| p.spec == spec_or_id || p.id == spec_or_id)
        .unwrap_or(GEMINI_FLASH_DEFAULT)
}

/// Estimates cost in micro-USD (1 USD = 1_000_000 micro-USD).
pub fn estimate_micro_usd(preset: ModelPreset, prompt_tokens: u64, completion_tokens: u64) -> u64 {
    let input = prompt_tokens.saturating_mul(preset.input_micro_usd_per_k) / 1000;
    let output = completion_tokens.saturating_mul(preset.output_micro_usd_per_k) / 1000;
    input.saturating_add(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_gemini_flash_and_lookup_works() {
        assert_eq!(PRESETS[0].spec, "gemini:gemini-2.5-flash");
        assert_eq!(find_preset("gemini-computer-use:gemini-4-neon").id, "gemini-4-neon");
        assert_eq!(find_preset("gemini-live-1").spec, "gemini-live:gemini-live-1");
        assert_eq!(find_preset("unknown").spec, GEMINI_FLASH_DEFAULT.spec);
    }

    #[test]
    fn cost_estimate_scales_with_tokens() {
        let micro = estimate_micro_usd(GEMINI_FLASH_DEFAULT, 100_000, 10_000);
        // 100k * 150 / 1000 = 15_000; 10k * 600 / 1000 = 6_000 -> 21_000 micro-USD ($0.021)
        assert_eq!(micro, 21_000);
    }
}
