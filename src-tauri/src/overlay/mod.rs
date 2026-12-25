pub mod win_fx;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OverlayEvent {
    CursorMove {
        x: f64,
        y: f64,
        duration_ms: u32,
        state: String,
        label: Option<String>,
    },
    CursorIdle,
    ClickRipple {
        x: f64,
        y: f64,
        button: String,
    },
    HighlightBox {
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        label: Option<String>,
    },
    ClearHighlights,
    KeyHud {
        text: String,
    },
    HandoverFlash {
        message: String,
    },
}

pub fn emit_overlay(app: &AppHandle, event: OverlayEvent) {
    let _ = app.emit_to("overlay", "berafall://overlay", event);
}
