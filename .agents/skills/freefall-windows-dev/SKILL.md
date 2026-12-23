---
name: freefall-windows-dev
description: Conventions, safety invariants, and Thai/Gemini defaults for developing Freefall for Windows (`clients/windows/` and `clients/core/`).
---

# Freefall Windows Development Guide

## Dependency & Architecture Rules
- `clients/Cargo.toml` pins exact versions (`=x.y.z`) and builds with `--locked`. Prefer existing crates (`windows = "=0.62.2"`, `serde`, `serde_json`) over adding heavy GUI dependencies.
- Keep state, policy, parsing, persistence, and cost calculations in OS-neutral modules (`clients/windows/src/gui/`, `clients/windows/src/keys.rs`, `clients/core/src/`) so they compile and pass `cargo test` on Linux.
- Gate Win32 API calls behind `#[cfg(windows)]` inside `clients/windows/src/win/`.

## Thai & Windows UX Invariants
- Use `Alt+Space` (not `Ctrl+Space`) as the default global hotkey so it does not collide with Thai/English layout switching.
- Keep Thai combining marks (`U+0E31`, `U+0E34..=U+0E3A`, `U+0E47..=U+0E4E`) grouped with their base consonant in `pace_typing()` (`clients/windows/src/keys.rs`).
- Never print or store `GEMINI_API_KEY` inside config files; read from Windows environment variables.

## Safety Invariants
- Keep `--mode drive` refused unless `--accept-drive` is explicitly supplied.
- On Windows, confirm Drive mode with a native `MessageBoxW` defaulting to **No** (`MB_DEFBUTTON2`) unless `--yes` is passed.

## Verification
- On Linux: run `cargo test -p freefall-client-core -p freefall-windows`.
- Clearly note that `#[cfg(windows)]` modules require compilation and smoke testing on Windows 10/11 (`cargo build --release --locked -p freefall-windows`).
