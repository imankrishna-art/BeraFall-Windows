mod agent;
mod capture;
mod config;
mod input;
mod llm;
mod overlay;
mod safety;
mod tasks;
mod voice;

use agent::{AgentOrchestrator, PillEvent};
use capture::{CaptureStats, LiveCaptureBuffer};
use config::{AppSettings, SystemInfo};
use llm::catalog::{model_catalog, DesktopModelPackage};
use llm::downloader::download_and_verify;
use llm::llama_server::{resolve_llama_server_path, LlamaEngineInfo, LlamaServerManager, LlmStatus};
use overlay::win_fx;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Arc,
};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
use tokio::sync::RwLock;

struct AppState {
    settings: Arc<RwLock<AppSettings>>,
    capture: Arc<LiveCaptureBuffer>,
    llm: Arc<LlamaServerManager>,
    agent: Arc<AgentOrchestrator>,
    last_esc_ms: Arc<AtomicU64>,
}

#[tauri::command]
async fn get_system_info() -> SystemInfo {
    config::collect_system_info()
}

#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> Result<AppSettings, String> {
    Ok(state.settings.read().await.clone())
}

#[tauri::command]
async fn save_settings(state: State<'_, AppState>, settings: AppSettings) -> Result<AppSettings, String> {
    config::save_settings(&settings).map_err(|e| e.to_string())?;
    *state.settings.write().await = settings.clone();
    Ok(settings)
}

#[tauri::command]
fn get_model_catalog() -> Vec<DesktopModelPackage> {
    model_catalog()
}

#[tauri::command]
async fn download_model_package(
    app: AppHandle,
    state: State<'_, AppState>,
    model_id: String,
) -> Result<AppSettings, String> {
    let pkg = model_catalog()
        .into_iter()
        .find(|m| m.id == model_id)
        .ok_or_else(|| "মডেল পাওয়া যায়নি".to_string())?;

    let main_path = download_and_verify(&app, &pkg.main_model)
        .await
        .map_err(|e| e.to_string())?;
    let mmproj_path = download_and_verify(&app, &pkg.mmproj)
        .await
        .map_err(|e| e.to_string())?;

    let mut cfg = state.settings.write().await;
    cfg.active_model_id = pkg.id;
    cfg.model_path = main_path.to_string_lossy().to_string();
    cfg.mmproj_path = mmproj_path.to_string_lossy().to_string();
    config::save_settings(&cfg).map_err(|e| e.to_string())?;
    Ok(cfg.clone())
}

#[tauri::command]
async fn get_llama_engine_info(app: AppHandle, state: State<'_, AppState>) -> Result<LlamaEngineInfo, String> {
    let cfg = state.settings.read().await.clone();
    Ok(resolve_llama_server_path(&app, &cfg))
}

#[tauri::command]
async fn start_local_llm(app: AppHandle, state: State<'_, AppState>) -> Result<LlmStatus, String> {
    let cfg = state.settings.read().await.clone();
    state.llm.start(&app, &cfg).await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn stop_local_llm(state: State<'_, AppState>) -> Result<(), String> {
    state.llm.stop().await;
    Ok(())
}

#[tauri::command]
async fn get_capture_stats(state: State<'_, AppState>) -> Result<CaptureStats, String> {
    Ok(state.capture.stats())
}

#[tauri::command]
async fn start_capture(state: State<'_, AppState>) -> Result<CaptureStats, String> {
    let fps = state.settings.read().await.capture_fps;
    state.capture.start(fps);
    Ok(state.capture.stats())
}

#[tauri::command]
async fn stop_capture(state: State<'_, AppState>) -> Result<CaptureStats, String> {
    state.capture.stop();
    Ok(state.capture.stats())
}

#[tauri::command]
async fn submit_goal(
    app: AppHandle,
    state: State<'_, AppState>,
    goal: String,
) -> Result<(), String> {
    let trimmed = goal.trim().to_string();
    if trimmed.is_empty() {
        return Ok(());
    }
    let cfg = state.settings.read().await.clone();
    let capture = Arc::clone(&state.capture);
    let llm = Arc::clone(&state.llm);
    let agent = Arc::clone(&state.agent);

    // Ensure 60 FPS DXGI stream is active while running any task.
    capture.start(cfg.capture_fps);

    tauri::async_runtime::spawn(async move {
        agent.run_goal(app, trimmed, cfg, capture, llm).await;
    });
    Ok(())
}

#[tauri::command]
async fn stop_agent(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.agent.stop_immediately(&app).await;
    Ok(())
}

#[tauri::command]
async fn resolve_confirm(state: State<'_, AppState>, approved: bool) -> Result<(), String> {
    state.agent.resolve_confirm(approved).await;
    Ok(())
}

#[tauri::command]
async fn check_wake_word(state: State<'_, AppState>, transcript: String) -> Result<bool, String> {
    let cfg = state.settings.read().await;
    if !cfg.wake_word_enabled {
        return Ok(false);
    }
    Ok(voice::matches_wake_word(&transcript, &cfg.wake_word))
}

#[tauri::command]
async fn get_voice_status(state: State<'_, AppState>) -> Result<voice::VoiceStatus, String> {
    let cfg = state.settings.read().await;
    Ok(voice::voice_status(&cfg.wake_word, &cfg.stt_language))
}

#[tauri::command]
async fn run_cleanup_scan() -> tasks::pc_cleanup::CleanupScanReport {
    tasks::pc_cleanup::scan_temp_files()
}

#[tauri::command]
async fn finish_splash(app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    let (sw, sh) = win_fx::primary_screen_size();

    if let Some(overlay) = app.get_webview_window("overlay") {
        let _ = overlay.set_position(PhysicalPosition::new(0, 0));
        let _ = overlay.set_size(PhysicalSize::new(sw.max(800) as u32, sh.max(600) as u32));
        win_fx::apply_click_through_overlay(&overlay);
        let _ = overlay.show();
    }

    if let Some(pill) = app.get_webview_window("pill") {
        let pill_w = 520i32;
        let x = ((sw - pill_w) / 2).max(16);
        let y = 22i32;
        let _ = pill.set_position(PhysicalPosition::new(x, y));
        win_fx::exclude_from_capture(&pill);
        let _ = pill.show();
        let _ = pill.emit("berafall://pill", PillEvent::Idle);
    }

    let fps = state.settings.read().await.capture_fps;
    state.capture.start(fps);

    if let Some(splash) = app.get_webview_window("splash") {
        let _ = splash.hide();
    }
    Ok(())
}

#[tauri::command]
fn open_settings_window(app: AppHandle) {
    if let Some(win) = app.get_webview_window("settings") {
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn run() {
    let initial_settings = config::load_settings();
    let capture = Arc::new(LiveCaptureBuffer::new(initial_settings.capture_fps));
    let llm = Arc::new(LlamaServerManager::new());
    let agent = Arc::new(AgentOrchestrator::new());

    let state = AppState {
        settings: Arc::new(RwLock::new(initial_settings)),
        capture,
        llm,
        agent,
        last_esc_ms: Arc::new(AtomicU64::new(0)),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    let st = app.state::<AppState>();
                    if shortcut.matches(Modifiers::CONTROL, Code::Space) {
                        if let Some(pill) = app.get_webview_window("pill") {
                            let _ = pill.show();
                            let _ = pill.set_focus();
                            let _ = app.emit_to("pill", "berafall://focus-input", ());
                        }
                    } else if shortcut.matches(Modifiers::empty(), Code::Escape) {
                        // Double-tap Escape within 900ms stops BeraFall immediately.
                        let now = now_ms();
                        let prev = st.last_esc_ms.swap(now, Ordering::SeqCst);
                        if now.saturating_sub(prev) <= 900 {
                            let handle = app.clone();
                            let ag = Arc::clone(&st.agent);
                            tauri::async_runtime::spawn(async move {
                                ag.stop_immediately(&handle).await;
                            });
                        }
                    }
                })
                .build(),
        )
        .manage(state)
        .setup(|app| {
            // Register global shortcuts cleanly (ignore if occupied by another app).
            let ctrl_space = Shortcut::new(Some(Modifiers::CONTROL), Code::Space);
            let esc = Shortcut::new(None, Code::Escape);
            let _ = app.global_shortcut().register(ctrl_space);
            let _ = app.global_shortcut().register(esc);

            // System tray icon & menu.
            let show_pill = MenuItem::with_id(app, "show_pill", "Show BeraFall Pill", true, None::<&str>)?;
            let open_settings = MenuItem::with_id(app, "settings", "Settings & Models", true, None::<&str>)?;
            let stop_task = MenuItem::with_id(app, "stop", "Stop Active Task (Esc×2)", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit BeraFall", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_pill, &open_settings, &stop_task, &quit])?;

            if let Some(icon) = app.default_window_icon().cloned() {
                let _ = TrayIconBuilder::new()
                    .icon(icon)
                    .menu(&menu)
                    .tooltip("BeraFall — ANKAN CORPORATION")
                    .on_menu_event(|app, ev| match ev.id().as_ref() {
                        "show_pill" => {
                            if let Some(pill) = app.get_webview_window("pill") {
                                let _ = pill.show();
                                let _ = pill.set_focus();
                            }
                        }
                        "settings" => {
                            if let Some(win) = app.get_webview_window("settings") {
                                let _ = win.show();
                                let _ = win.set_focus();
                            }
                        }
                        "stop" => {
                            let st = app.state::<AppState>();
                            let ag = Arc::clone(&st.agent);
                            let handle = app.clone();
                            tauri::async_runtime::spawn(async move {
                                ag.stop_immediately(&handle).await;
                            });
                        }
                        "quit" => {
                            let st = app.state::<AppState>();
                            st.capture.stop();
                            let llm = Arc::clone(&st.llm);
                            tauri::async_runtime::block_on(async move {
                                llm.stop().await;
                            });
                            app.exit(0);
                        }
                        _ => {}
                    })
                    .build(app);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_system_info,
            get_settings,
            save_settings,
            get_model_catalog,
            download_model_package,
            get_llama_engine_info,
            start_local_llm,
            stop_local_llm,
            get_capture_stats,
            start_capture,
            stop_capture,
            submit_goal,
            stop_agent,
            resolve_confirm,
            check_wake_word,
            get_voice_status,
            run_cleanup_scan,
            finish_splash,
            open_settings_window
        ])
        .run(tauri::generate_context!())
        .expect("error while running BeraFall for Windows");
}
