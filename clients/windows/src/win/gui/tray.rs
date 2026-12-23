//! System tray icon using `Shell_NotifyIconW`.

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{IDI_APPLICATION, LoadIconW, WM_APP};

pub const WM_TRAYICON: u32 = WM_APP + 10;
pub const TRAY_UID: u32 = 1;

pub struct TrayIcon {
    hwnd: HWND,
    active: bool,
}

impl TrayIcon {
    pub fn install(hwnd: HWND, tooltip: &str) -> Result<Self, String> {
        let mut tip = [0u16; 128];
        for (dst, src) in tip.iter_mut().zip(tooltip.encode_utf16()) {
            *dst = src;
        }
        // SAFETY: loading a standard system icon and registering a tray entry.
        let icon = unsafe { LoadIconW(None, IDI_APPLICATION) }
            .map_err(|e| format!("tray LoadIconW: {e}"))?;
        let data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: TRAY_UID,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAYICON,
            hIcon: icon,
            szTip: tip,
            ..Default::default()
        };
        let added = unsafe { Shell_NotifyIconW(NIM_ADD, &data) };
        if !added.as_bool() {
            return Err("Shell_NotifyIconW(NIM_ADD) failed".into());
        }
        Ok(TrayIcon { hwnd, active: true })
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        if self.active {
            let data = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.hwnd,
                uID: TRAY_UID,
                ..Default::default()
            };
            // SAFETY: removes the tray icon registered by `install`.
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &data);
            }
        }
    }
}
