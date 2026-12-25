pub mod planner;

use crate::agent::planner::{parse_action_json, quick_bootstrap_action};
use crate::capture::LiveCaptureBuffer;
use crate::config::{AppSettings, HANDOVER_MESSAGE};
use crate::input::win_input;
use crate::llm::llama_server::LlamaServerManager;
use crate::overlay::{emit_overlay, win_fx, OverlayEvent};
use crate::safety::{check_action_confirmation, check_screen_safety, SafetyVerdict};
use crate::tasks::{app_launcher, pc_cleanup};
use serde::Serialize;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tauri::{AppHandle, Emitter};
use tokio::sync::{oneshot, Mutex};

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PillEvent {
    Status { text: String, phase: String },
    Confirm { id: String, summary: String, timeout_sec: u32 },
    Handover { message: String },
    Reply { text: String },
    Idle,
}

pub struct AgentOrchestrator {
    cancel_flag: Arc<AtomicBool>,
    running: Arc<AtomicBool>,
    pending_confirm: Arc<Mutex<Option<oneshot::Sender<bool>>>>,
}

impl AgentOrchestrator {
    pub fn new() -> Self {
        Self {
            cancel_flag: Arc::new(AtomicBool::new(false)),
            running: Arc::new(AtomicBool::new(false)),
            pending_confirm: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn stop_immediately(&self, app: &AppHandle) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        if let Some(tx) = self.pending_confirm.lock().await.take() {
            let _ = tx.send(false);
        }
        self.running.store(false, Ordering::SeqCst);
        emit_overlay(app, OverlayEvent::ClearHighlights);
        emit_overlay(app, OverlayEvent::CursorIdle);
        let _ = app.emit_to(
            "pill",
            "berafall://pill",
            PillEvent::Reply {
                text: "থামানো হয়েছে।".to_string(),
            },
        );
    }

    pub async fn resolve_confirm(&self, approved: bool) {
        if let Some(tx) = self.pending_confirm.lock().await.take() {
            let _ = tx.send(approved);
        }
    }

    async fn wait_confirm(&self, app: &AppHandle, summary: String) -> bool {
        let (tx, rx) = oneshot::channel();
        *self.pending_confirm.lock().await = Some(tx);
        let _ = app.emit_to(
            "pill",
            "berafall://pill",
            PillEvent::Confirm {
                id: format!(
                    "confirm-{}",
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis())
                        .unwrap_or(0)
                ),
                summary,
                timeout_sec: 15,
            },
        );
        match tokio::time::timeout(std::time::Duration::from_secs(15), rx).await {
            Ok(Ok(true)) => true,
            _ => {
                let _ = self.pending_confirm.lock().await.take();
                false
            }
        }
    }

    /// Runs a high-level autonomous goal end-to-end without nagging intermediate questions.
    /// Stops ONLY on: CAPTCHA/Password/OTP/Blocked App, destructive/print Confirm Gate, or Human Override.
    pub async fn run_goal(
        &self,
        app: AppHandle,
        goal: String,
        settings: AppSettings,
        capture: Arc<LiveCaptureBuffer>,
        llm: Arc<LlamaServerManager>,
    ) {
        if self.running.swap(true, Ordering::SeqCst) {
            let _ = app.emit_to(
                "pill",
                "berafall://pill",
                PillEvent::Status {
                    text: "আগের কাজ চলছে — থামাতে Esc×2 চাপো।".to_string(),
                    phase: "working".to_string(),
                },
            );
            return;
        }
        self.cancel_flag.store(false, Ordering::SeqCst);

        let _ = app.emit_to(
            "pill",
            "berafall://pill",
            PillEvent::Status {
                text: "স্ক্রিন দেখছি...".to_string(),
                phase: "scanning".to_string(),
            },
        );

        let mut history: Vec<String> = Vec::new();
        let (sw, sh) = win_fx::primary_screen_size();
        let max_steps = 12usize;

        for step_idx in 0..max_steps {
            if self.cancel_flag.load(Ordering::Relaxed) {
                break;
            }

            let title = win_input::foreground_window_title();
            if let SafetyVerdict::Handover { message, .. } =
                check_screen_safety(&title, "", &settings.blocked_apps)
            {
                emit_overlay(&app, OverlayEvent::HandoverFlash { message: message.clone() });
                let _ = app.emit_to("pill", "berafall://pill", PillEvent::Handover { message });
                break;
            }

            // Use fast deterministic bootstrap on step 0 when applicable.
            let next_action = if step_idx == 0 {
                if let Some(a) = quick_bootstrap_action(&goal) {
                    Some(a)
                } else {
                    None
                }
            } else {
                None
            };

            let action = match next_action {
                Some(a) => a,
                None => {
                    if !llm.is_healthy().await {
                        let _ = app.emit_to(
                            "pill",
                            "berafall://pill",
                            PillEvent::Reply {
                                text: "লোকাল LLM চালু নেই — Settings → Model Manager থেকে মডেল চালু করো।".to_string(),
                            },
                        );
                        break;
                    }
                    let frame = capture.latest_frame();
                    let jpeg_ref = frame.as_ref().map(|f| f.jpeg_bytes.as_slice());
                    match llm.decide_next_action(&goal, &history, &title, jpeg_ref).await {
                        Ok(raw) => match parse_action_json(&raw) {
                            Some(parsed) => parsed,
                            None => {
                                let _ = app.emit_to(
                                    "pill",
                                    "berafall://pill",
                                    PillEvent::Reply {
                                        text: "মডেল থেকে বৈধ JSON পাওয়া যায়নি, থামালাম।".to_string(),
                                    },
                                );
                                break;
                            }
                        },
                        Err(e) => {
                            let _ = app.emit_to(
                                "pill",
                                "berafall://pill",
                                PillEvent::Reply {
                                    text: format!("LLM এরর: {e}"),
                                },
                            );
                            break;
                        }
                    }
                }
            };

            // Action-level safety check.
            match check_action_confirmation(
                &action.action,
                if action.label.is_empty() { &action.text } else { &action.label },
                settings.confirm_before_destructive,
                settings.confirm_before_print,
            ) {
                SafetyVerdict::Handover { message, .. } => {
                    emit_overlay(&app, OverlayEvent::HandoverFlash { message: message.clone() });
                    let _ = app.emit_to("pill", "berafall://pill", PillEvent::Handover { message });
                    break;
                }
                SafetyVerdict::Confirm { summary, .. } => {
                    if !self.wait_confirm(&app, summary).await {
                        let _ = app.emit_to(
                            "pill",
                            "berafall://pill",
                            PillEvent::Reply {
                                text: "বাতিল করা হয়েছে।".to_string(),
                            },
                        );
                        break;
                    }
                }
                SafetyVerdict::Allow => {}
            }

            let px = (action.x.clamp(0.0, 1000.0) / 1000.0) * sw.max(1) as f64;
            let py = (action.y.clamp(0.0, 1000.0) / 1000.0) * sh.max(1) as f64;

            match action.action.as_str() {
                "done" => {
                    let msg = if action.message.is_empty() {
                        "ভাই, হয়ে গেছে।".to_string()
                    } else {
                        action.message
                    };
                    let _ = app.emit_to("pill", "berafall://pill", PillEvent::Reply { text: msg });
                    break;
                }
                "handover" => {
                    let msg = if action.message.is_empty() {
                        HANDOVER_MESSAGE.to_string()
                    } else {
                        action.message
                    };
                    emit_overlay(&app, OverlayEvent::HandoverFlash { message: msg.clone() });
                    let _ = app.emit_to("pill", "berafall://pill", PillEvent::Handover { message: msg });
                    break;
                }
                "open_app" => {
                    let label = if action.label.is_empty() {
                        format!("{} খুলছি...", action.text)
                    } else {
                        action.label.clone()
                    };
                    let _ = app.emit_to(
                        "pill",
                        "berafall://pill",
                        PillEvent::Status {
                            text: label.clone(),
                            phase: "working".to_string(),
                        },
                    );
                    match app_launcher::launch_app(&action.text) {
                        Ok(launched) => {
                            history.push(format!("open_app({launched})"));
                            tokio::time::sleep(std::time::Duration::from_millis(900)).await;
                        }
                        Err(e) => {
                            let _ = app.emit_to(
                                "pill",
                                "berafall://pill",
                                PillEvent::Reply {
                                    text: format!("{e}"),
                                },
                            );
                            break;
                        }
                    }
                }
                "cleanup_scan" => {
                    let report = pc_cleanup::scan_temp_files();
                    let mb = report.total_bytes as f64 / 1_048_576.0;
                    if report.file_count == 0 {
                        let _ = app.emit_to(
                            "pill",
                            "berafall://pill",
                            PillEvent::Reply {
                                text: "ভাই, ক্লিন করার মতো Temp ফাইল নেই।".to_string(),
                            },
                        );
                        break;
                    }
                    let summary = format!(
                        "{}টা Temp ফাইল ({mb:.1} MB) মুছে PC ফাস্ট করবো?",
                        report.file_count
                    );
                    if self.wait_confirm(&app, summary).await {
                        let cleaned = pc_cleanup::delete_temp_files(&report);
                        let freed_mb = cleaned.freed_bytes as f64 / 1_048_576.0;
                        let _ = app.emit_to(
                            "pill",
                            "berafall://pill",
                            PillEvent::Reply {
                                text: format!(
                                    "ভাই, হয়ে গেছে — {}টা ফাইল ({freed_mb:.1} MB) ক্লিন করেছি।",
                                    cleaned.deleted_files
                                ),
                            },
                        );
                    } else {
                        let _ = app.emit_to(
                            "pill",
                            "berafall://pill",
                            PillEvent::Reply {
                                text: "ক্লিনআপ বাতিল করা হয়েছে।".to_string(),
                            },
                        );
                    }
                    break;
                }
                "click" | "double_click" | "right_click" => {
                    let btn = match action.action.as_str() {
                        "double_click" => "double",
                        "right_click" => "right",
                        _ => "left",
                    };
                    if let Err(e) = win_input::smooth_move_and_click(
                        &app,
                        px,
                        py,
                        if action.label.is_empty() { None } else { Some(action.label.clone()) },
                        btn,
                        &self.cancel_flag,
                    )
                    .await
                    {
                        let msg = if e.to_string().contains("human_override") {
                            "তুমি মাউস নিয়েছো — আমি থেমে গেছি।"
                        } else {
                            "থামানো হয়েছে।"
                        };
                        let _ = app.emit_to("pill", "berafall://pill", PillEvent::Reply { text: msg.to_string() });
                        break;
                    }
                    history.push(format!("{}({:.0},{:.0})", action.action, action.x, action.y));
                    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
                }
                "type" => {
                    emit_overlay(
                        &app,
                        OverlayEvent::KeyHud {
                            text: if action.label.is_empty() { "Typing...".to_string() } else { action.label.clone() },
                        },
                    );
                    win_input::type_unicode_text(&action.text);
                    history.push("type(...)".to_string());
                    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                }
                "hotkey" => {
                    let chord = action.keys.join("+");
                    emit_overlay(&app, OverlayEvent::KeyHud { text: chord.clone() });
                    win_input::send_hotkey(&action.keys);
                    history.push(format!("hotkey({chord})"));
                    tokio::time::sleep(std::time::Duration::from_millis(350)).await;
                }
                "scroll" => {
                    emit_overlay(
                        &app,
                        OverlayEvent::KeyHud {
                            text: if action.delta < 0 { "Scroll ↓" } else { "Scroll ↑" }.to_string(),
                        },
                    );
                    win_input::scroll_wheel(action.delta);
                    history.push(format!("scroll({})", action.delta));
                    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                }
                "highlight" => {
                    let bw = (action.w.max(40.0) / 1000.0) * sw.max(1) as f64;
                    let bh = (action.h.max(40.0) / 1000.0) * sh.max(1) as f64;
                    emit_overlay(
                        &app,
                        OverlayEvent::HighlightBox {
                            x: px,
                            y: py,
                            width: bw,
                            height: bh,
                            label: if action.label.is_empty() { None } else { Some(action.label.clone()) },
                        },
                    );
                    let _ = app.emit_to(
                        "pill",
                        "berafall://pill",
                        PillEvent::Reply {
                            text: if action.message.is_empty() {
                                "এই যে দেখিয়ে দিলাম।".to_string()
                            } else {
                                action.message
                            },
                        },
                    );
                    break;
                }
                other => {
                    let _ = app.emit_to(
                        "pill",
                        "berafall://pill",
                        PillEvent::Reply {
                            text: format!("অজানা অ্যাকশন: {other}"),
                        },
                    );
                    break;
                }
            }
        }

        emit_overlay(&app, OverlayEvent::CursorIdle);
        self.running.store(false, Ordering::SeqCst);
    }
}
