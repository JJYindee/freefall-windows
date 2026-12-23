//! Click-through transparent highlight overlay (`WS_EX_LAYERED | WS_EX_TRANSPARENT`).

use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, LWA_ALPHA, SW_HIDE, SW_SHOWNOACTIVATE, SetLayeredWindowAttributes,
    SetWindowPos, ShowWindow, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
    HWND_TOPMOST, SWP_NOACTIVATE,
};
use windows::core::PCWSTR;

use crate::gui::state::OverlayBox;

pub struct OverlayWindow {
    hwnd: HWND,
}

impl OverlayWindow {
    pub fn create() -> Result<Self, String> {
        let class: Vec<u16> = "STATIC".encode_utf16().chain(std::iter::once(0)).collect();
        let title: Vec<u16> = "Freefall Overlay".encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: creates a click-through, topmost layered popup window.
        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                PCWSTR(class.as_ptr()),
                PCWSTR(title.as_ptr()),
                WS_POPUP,
                0,
                0,
                1,
                1,
                None,
                None,
                None,
                None,
            )
        }
        .map_err(|e| format!("overlay CreateWindowExW: {e}"))?;
        unsafe {
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 140, LWA_ALPHA);
        }
        Ok(OverlayWindow { hwnd })
    }

    pub fn show(&self, target: &OverlayBox) {
        // SAFETY: repositions and shows the overlay without stealing focus.
        unsafe {
            let _ = SetWindowPos(
                self.hwnd,
                Some(HWND_TOPMOST),
                target.x,
                target.y,
                target.width,
                target.height,
                SWP_NOACTIVATE,
            );
            let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
        }
    }

    pub fn hide(&self) {
        // SAFETY: hides the overlay window.
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }
}

impl Drop for OverlayWindow {
    fn drop(&mut self) {
        // SAFETY: destroys the overlay window owned by this struct.
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}
