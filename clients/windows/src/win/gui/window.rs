//! Main Win32 native GUI window and message loop (`#[cfg(windows)]`).

use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, MSG, PostQuitMessage,
    RegisterClassW, SW_HIDE, SW_SHOW, ShowWindow, TranslateMessage, WM_CLOSE, WM_DESTROY, WM_HOTKEY,
    WNDCLASSW, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};
use windows::core::PCWSTR;

use super::hotkey::{HOTKEY_ID, HotkeyGuard};
use super::overlay::OverlayWindow;
use super::tray::{TrayIcon, WM_TRAYICON};
use crate::gui::state::GuiState;

static STATE: OnceLock<Mutex<GuiState>> = OnceLock::new();

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_HOTKEY if wparam.0 as i32 == HOTKEY_ID => {
            // SAFETY: toggles visibility on Alt+Space without closing.
            unsafe {
                let _ = ShowWindow(hwnd, SW_SHOW);
            }
            LRESULT(0)
        }
        WM_TRAYICON => {
            // Double-click or left-click restores window (WM_LBUTTONUP = 0x0202).
            if lparam.0 as u32 == 0x0202 || lparam.0 as u32 == 0x0203 {
                unsafe {
                    let _ = ShowWindow(hwnd, SW_SHOW);
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            // Minimize/hide to system tray instead of exiting.
            unsafe {
                let _ = ShowWindow(hwnd, SW_HIDE);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

pub fn run_event_loop(initial: GuiState) -> Result<(), String> {
    let _ = STATE.set(Mutex::new(initial));
    let class_name = wide("FreefallWindowsGui");
    let title = wide("Freefall for Windows (Alt+Space)");

    // SAFETY: registers the window class and creates the main native Win32 window.
    let hwnd = unsafe {
        let hinstance = GetModuleHandleW(None).map_err(|e| format!("GetModuleHandleW: {e}"))?;
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: hinstance.into(),
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);
        CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title.as_ptr()),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            720,
            560,
            None,
            None,
            Some(hinstance.into()),
            None,
        )
        .map_err(|e| format!("CreateWindowExW: {e}"))?
    };

    let _tray = TrayIcon::install(hwnd, "Freefall (Alt+Space)");
    let _hotkey = HotkeyGuard::register_alt_space(hwnd);
    let _overlay = OverlayWindow::create();

    let mut msg = MSG::default();
    // SAFETY: standard Win32 message loop.
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}
