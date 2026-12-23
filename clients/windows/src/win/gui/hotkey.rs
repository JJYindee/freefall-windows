//! Global hotkey registration (`Alt+Space` by default, avoiding Thai `Ctrl+Space`).

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, RegisterHotKey, UnregisterHotKey, VK_SPACE};

pub const HOTKEY_ID: i32 = 1;

pub struct HotkeyGuard {
    hwnd: HWND,
    registered: bool,
}

impl HotkeyGuard {
    pub fn register_alt_space(hwnd: HWND) -> Result<Self, String> {
        // SAFETY: hwnd belongs to the calling thread's message loop.
        let ok = unsafe { RegisterHotKey(Some(hwnd), HOTKEY_ID, MOD_ALT, VK_SPACE.0 as u32) };
        match ok {
            Ok(()) => Ok(HotkeyGuard {
                hwnd,
                registered: true,
            }),
            Err(e) => Err(format!("could not register Alt+Space hotkey: {e}")),
        }
    }
}

impl Drop for HotkeyGuard {
    fn drop(&mut self) {
        if self.registered {
            // SAFETY: unregisters the hotkey created by `register_alt_space`.
            unsafe {
                let _ = UnregisterHotKey(Some(self.hwnd), HOTKEY_ID);
            }
        }
    }
}
