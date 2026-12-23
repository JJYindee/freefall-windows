# Freefall for Windows — Handoff Notes (2026-12-23)

เอกสารนี้สรุปความคืบหน้าสำหรับเปิดทำต่อบนเครื่อง **Windows 10/11** ใน Antigravity

## สถานะล่าสุด (Branch: `windows-improvements`)

งานทั้งหมดถูกเขียนและ commit ไว้บน branch `windows-improvements` โดยผ่านชุดทดสอบ Rust ฝั่ง Linux เรียบร้อยแล้ว:
```bash
cargo test --offline -p freefall-client-core -p freefall-windows
# freefall-windows: 100 passed; 0 failed
# brain_connection_hint: 2 passed
# brain_platform: 1 passed
```

## สิ่งที่ทำเสร็จแล้ว

1. **Drive Mode Consent Flow (`--mode drive --accept-drive`)**
   - `clients/core/src/runner.rs`: เพิ่ม flag `--accept-drive` (ปฏิเสธ `--mode drive` โดยค่าเริ่มต้นเพื่อความปลอดภัย)
   - `clients/windows/src/win/mod.rs`: เพิ่ม `confirm_drive()` แสดงหน้าต่าง Native Windows `MessageBoxW` (ปุ่มเริ่มต้น **No**) ก่อนควบคุมเมาส์/คีย์บอร์ดจริง
   - `clients/windows/src/lib.rs`: เชื่อม `confirm_drive()` เมื่อรัน Drive mode บน Windows (ยกเว้นส่ง `--yes`)

2. **Rust Native GUI (`--gui`) — zero new external crates**
   - ใช้เฉพาะ crate ที่ล็อกไว้แล้วใน `clients/Cargo.toml`: `windows = "=0.62.2"`, `serde`, `serde_json`
   - **OS-neutral core (`clients/windows/src/gui/`)** — เทสบน Linux ผ่านทั้งหมด:
     - `models.rs`: Gemini presets (`gemini:gemini-2.5-flash` default, `gemini-computer-use:gemini-4-neon`, `gemini-live:gemini-live-1`) + ประมาณการราคา micro-USD
     - `history.rs`: ประวัติคำสั่ง (สูงสุด 200 รายการ ค้นหาได้) + user memory (`language: "th"`)
     - `routines.rs`: Quick routines พร้อมคำสั่งเริ่มต้นภาษาไทย
     - `usage.rs`: ตัวนับ Token และประมาณการค่าใช้จ่าย USD
     - `policy.rs`: Balanced safety rules (App Blocklist + Approve/Deny สำหรับคำสั่งเสี่ยงและ Drive mode + Pause/Resume state machine)
     - `mcp.rs`: สวิตช์เปิด/ปิด MCP server connectors (`mcp-gui.json`)
     - `state.rs`: `GuiState` กลาง (default hotkey: `Alt+Space`)
   - **Native Win32 layer (`clients/windows/src/win/gui/`, `#[cfg(windows)]`)**:
     - `hotkey.rs`: Global hotkey `Alt+Space` (`RegisterHotKey`) เพื่อไม่ชนกับ `Ctrl+Space` ที่ใช้สลับภาษาไทย/อังกฤษ
     - `tray.rs`: System Tray icon (`Shell_NotifyIconW`)
     - `overlay.rs`: Click-through transparent highlight overlay (`WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST`)
     - `window.rs`: หน้าต่างหลัก Win32 และ message loop (กดปิด `X` เพื่อซ่อนลง Tray)

3. **รองรับภาษาไทย (Thai Unicode typing)**
   - `clients/windows/src/keys.rs`: เพิ่ม `is_combining_mark()` และปรับ `pace_typing()` ให้รวมสระบน/ล่างและวรรณยุกต์ไทย (`U+0E31`, `U+0E34..=U+0E3A`, `U+0E47..=U+0E4E`) เข้ากับพยัญชนะฐานใน `SendInput` ครั้งเดียวกัน พร้อม unit test

4. **Windows Packaging / Gemini Config / WinForms Fallback**
   - `clients/windows/packaging/config.gemini-windows.toml`
   - `clients/windows/packaging/setup-windows.ps1`
   - `clients/windows/packaging/Freefall-Tray.ps1`, `freefall-gui.cmd`, `Freefall.vbs`
   - `clients/windows/WINDOWS_TH.md`

5. **Workspace Skill (`/learn`)**
   - `.agents/skills/freefall-windows-dev/SKILL.md`: บันทึกกติกาและข้อกำหนดของโปรเจกต์ไว้ให้ Antigravity โหลดอัตโนมัติ

---

## สิ่งที่ต้องทำต่อบนเครื่อง Windows 10/11

1. **คอมไพล์และตรวจ error ฝั่ง `#[cfg(windows)]` (ยังไม่เคย compile บน Windows)**
   ```powershell
   git checkout windows-improvements
   cd clients
   cargo build --release --locked -p freefall-windows
   ```
2. **ทดสอบเปิด Native GUI**
   ```powershell
   .\target\release\freefall-windows.exe --gui
   ```
   - ตรวจ System Tray icon และ `WM_CLOSE` ซ่อนลง Tray
   - ตรวจ Global Hotkey `Alt+Space` ไม่ชนกับปุ่มเปลี่ยนภาษาไทย/อังกฤษ
   - ตรวจ Overlay click-through ไม่แย่ง focus
   - ตรวจ Drive mode `MessageBoxW` (ปุ่มเริ่มต้น **No**)
3. **งาน UI ถัดไปที่ควรต่อยอดใน `clients/windows/src/win/gui/window.rs`**
   - ผูก Win32 child controls (Edit box, ComboBox โหมด/โมเดล Gemini, ปุ่ม Run/Pause/Stop, Output Log, แท็บ Routines/History/Safety/MCP) เข้ากับ `STATE` (`GuiState`)
   - วาดกรอบสีและข้อความบน `overlay.rs` ใน `WM_PAINT`
   - เพิ่ม right-click context menu บน `tray.rs` (`Open`, `Pause/Resume`, `Open Config`, `Exit`)
   - เชื่อม `Run` button เข้ากับ `runner.rs` / `brain.rs` ใน background thread เพื่อสตรีมผลลัพธ์เข้า GUI แบบไม่บล็อก UI
