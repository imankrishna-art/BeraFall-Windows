use tauri::WebviewWindow;

/// Marks a Tauri window as excluded from DXGI/screen capture (`WDA_EXCLUDEFROMCAPTURE`)
/// so BeraFall's own cursor/halo/pill never confuse the local vision model.
#[cfg(target_os = "windows")]
pub fn exclude_from_capture(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE};

    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let _ = SetWindowDisplayAffinity(HWND(hwnd.0), WDA_EXCLUDEFROMCAPTURE);
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn exclude_from_capture(_window: &WebviewWindow) {}

/// Configures the fullscreen overlay window as click-through, topmost, non-activating,
/// and hidden from Alt-Tab (`WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE`).
#[cfg(target_os = "windows")]
pub fn apply_click_through_overlay(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HWND_TOPMOST,
        SWP_NOMOVE, SWP_NOSIZE, SWP_NOACTIVATE, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST, WS_EX_TRANSPARENT,
    };

    if let Ok(hwnd) = window.hwnd() {
        unsafe {
            let win = HWND(hwnd.0);
            let ex = GetWindowLongPtrW(win, GWL_EXSTYLE);
            let extra = (WS_EX_TRANSPARENT.0
                | WS_EX_LAYERED.0
                | WS_EX_TOPMOST.0
                | WS_EX_TOOLWINDOW.0
                | WS_EX_NOACTIVATE.0) as isize;
            let _ = SetWindowLongPtrW(win, GWL_EXSTYLE, ex | extra);
            let _ = SetWindowPos(
                win,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    let _ = window.set_ignore_cursor_events(true);
    exclude_from_capture(window);
}

#[cfg(not(target_os = "windows"))]
pub fn apply_click_through_overlay(window: &WebviewWindow) {
    let _ = window.set_ignore_cursor_events(true);
}

/// Returns primary display size `(width, height)` in physical pixels.
#[cfg(target_os = "windows")]
pub fn primary_screen_size() -> (i32, i32) {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}

#[cfg(not(target_os = "windows"))]
pub fn primary_screen_size() -> (i32, i32) {
    (1920, 1080)
}
