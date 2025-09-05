use raw_window_handle::RawWindowHandle;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
use windows_sys::Win32::UI::WindowsAndMessaging::IsIconic;

pub fn focus_window(handle: &RawWindowHandle) {
    let hwnd = match handle {
        RawWindowHandle::Win32(handle) => HWND::from(handle.hwnd),
        _ => return,
    };

    let is_minimized = is_minimized(hwnd);
    let is_focused = hwnd == unsafe { GetFocus() };

    if !is_minimized && !is_focused {
        unsafe { SetFocus(hwnd) };
    }
}

fn is_minimized(window: HWND) -> bool {
    unsafe { IsIconic(window) != false.into() }
}
