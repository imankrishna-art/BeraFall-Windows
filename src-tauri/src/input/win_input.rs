use crate::overlay::{emit_overlay, OverlayEvent};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::Duration;
use tauri::AppHandle;

/// Returns `(x, y)` of the real hardware OS cursor in screen pixels.
#[cfg(target_os = "windows")]
pub fn get_cursor_pos() -> (i32, i32) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    let mut pt = POINT::default();
    unsafe {
        if GetCursorPos(&mut pt).is_ok() {
            return (pt.x, pt.y);
        }
    }
    (0, 0)
}

#[cfg(not(target_os = "windows"))]
pub fn get_cursor_pos() -> (i32, i32) {
    (0, 0)
}

/// Returns active foreground window title for SafetyGuard checks.
#[cfg(target_os = "windows")]
pub fn foreground_window_title() -> String {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW};
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return String::new();
        }
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; (len + 1) as usize];
        let copied = GetWindowTextW(hwnd, &mut buf);
        String::from_utf16_lossy(&buf[..copied as usize])
    }
}

#[cfg(not(target_os = "windows"))]
pub fn foreground_window_title() -> String {
    String::new()
}

/// Moves the cursor smoothly with cubic-bezier easing while syncing the visual Sky Blue overlay pointer.
/// Implements "Your Mouse Wins": if the user physically fights/moves the mouse, immediately cancels.
pub async fn smooth_move_and_click(
    app: &AppHandle,
    target_x: f64,
    target_y: f64,
    label: Option<String>,
    button: &str,
    cancel_flag: &Arc<AtomicBool>,
) -> anyhow::Result<()> {
    let (start_x, start_y) = get_cursor_pos();
    let duration_ms = 340u32;
    let steps = 20u32;

    emit_overlay(
        app,
        OverlayEvent::CursorMove {
            x: target_x,
            y: target_y,
            duration_ms,
            state: "locking".to_string(),
            label,
        },
    );

    let mut expected_x = start_x;
    let mut expected_y = start_y;

    for i in 1..=steps {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err(anyhow::anyhow!("cancelled"));
        }
        // Check if physical user moved mouse significantly away from our expected path ("Your Mouse Wins").
        if i > 2 {
            let (cur_x, cur_y) = get_cursor_pos();
            let dx = (cur_x - expected_x).abs();
            let dy = (cur_y - expected_y).abs();
            if dx > 42 || dy > 42 {
                cancel_flag.store(true, Ordering::SeqCst);
                return Err(anyhow::anyhow!("human_override"));
            }
        }

        let t = i as f64 / steps as f64;
        // Smooth ease-in-out cubic
        let eased = if t < 0.5 {
            4.0 * t * t * t
        } else {
            1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
        };
        let nx = (start_x as f64 + (target_x - start_x as f64) * eased).round() as i32;
        let ny = (start_y as f64 + (target_y - start_y as f64) * eased).round() as i32;
        move_mouse_absolute(nx, ny);
        expected_x = nx;
        expected_y = ny;
        tokio::time::sleep(Duration::from_millis((duration_ms / steps) as u64)).await;
    }

    if cancel_flag.load(Ordering::Relaxed) {
        return Err(anyhow::anyhow!("cancelled"));
    }

    emit_overlay(
        app,
        OverlayEvent::ClickRipple {
            x: target_x,
            y: target_y,
            button: button.to_string(),
        },
    );
    click_button(button);
    Ok(())
}

#[cfg(target_os = "windows")]
pub fn move_mouse_absolute(x: i32, y: i32) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_MOVE, MOUSEINPUT,
    };
    let (sw, sh) = crate::overlay::win_fx::primary_screen_size();
    let nx = ((x as f64 * 65535.0) / (sw.max(2) - 1) as f64).round() as i32;
    let ny = ((y as f64 * 65535.0) / (sh.max(2) - 1) as f64).round() as i32;
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: nx,
                dy: ny,
                mouseData: 0,
                dwFlags: MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        let _ = SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn move_mouse_absolute(_x: i32, _y: i32) {}

#[cfg(target_os = "windows")]
pub fn click_button(button: &str) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
        MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEINPUT,
    };
    let (down, up) = if button.eq_ignore_ascii_case("right") {
        (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP)
    } else {
        (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP)
    };
    let mk = |flags| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    let seq = if button.eq_ignore_ascii_case("double") {
        vec![mk(down), mk(up), mk(down), mk(up)]
    } else {
        vec![mk(down), mk(up)]
    };
    unsafe {
        let _ = SendInput(&seq, std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn click_button(_button: &str) {}

/// Sends Unicode text directly via `SendInput(KEYEVENTF_UNICODE)` (works with Bengali + English!).
#[cfg(target_os = "windows")]
pub fn type_unicode_text(text: &str) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    };
    let mut inputs = Vec::with_capacity(text.len() * 2);
    for unit in text.encode_utf16() {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: Default::default(),
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: Default::default(),
                    wScan: unit,
                    dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
    }
    if !inputs.is_empty() {
        unsafe {
            let _ = SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
        }
    }
}

#[cfg(not(target_os = "windows"))]
pub fn type_unicode_text(_text: &str) {}

/// Scrolls mouse wheel (`delta`: positive = up, negative = down).
#[cfg(target_os = "windows")]
pub fn scroll_wheel(delta: i32) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_WHEEL, MOUSEINPUT,
    };
    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: (delta * 120) as u32,
                dwFlags: MOUSEEVENTF_WHEEL,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        let _ = SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn scroll_wheel(_delta: i32) {}

/// Sends a keyboard shortcut chord like `["Ctrl", "P"]` or `["Ctrl", "Shift", "S"]`.
#[cfg(target_os = "windows")]
pub fn send_hotkey(keys: &[String]) {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VIRTUAL_KEY,
        VK_CONTROL, VK_ESCAPE, VK_LWIN, VK_MENU, VK_RETURN, VK_SHIFT, VK_TAB,
    };
    let map_key = |k: &str| -> Option<VIRTUAL_KEY> {
        match k.to_ascii_lowercase().as_str() {
            "ctrl" | "control" => Some(VK_CONTROL),
            "shift" => Some(VK_SHIFT),
            "alt" => Some(VK_MENU),
            "win" | "meta" | "super" => Some(VK_LWIN),
            "enter" | "return" => Some(VK_RETURN),
            "esc" | "escape" => Some(VK_ESCAPE),
            "tab" => Some(VK_TAB),
            s if s.len() == 1 => {
                let ch = s.bytes().next()?.to_ascii_uppercase();
                Some(VIRTUAL_KEY(ch as u16))
            }
            _ => None,
        }
    };
    let vks: Vec<VIRTUAL_KEY> = keys.iter().filter_map(|k| map_key(k)).collect();
    if vks.is_empty() {
        return;
    }
    let mut seq = Vec::with_capacity(vks.len() * 2);
    for vk in &vks {
        seq.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: *vk,
                    wScan: 0,
                    dwFlags: Default::default(),
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
    }
    for vk in vks.iter().rev() {
        seq.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: *vk,
                    wScan: 0,
                    dwFlags: KEYEVENTF_KEYUP,
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        });
    }
    unsafe {
        let _ = SendInput(&seq, std::mem::size_of::<INPUT>() as i32);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn send_hotkey(_keys: &[String]) {}
