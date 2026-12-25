use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use sysinfo::System;

pub const APP_NAME: &str = "BeraFall";
pub const DEVELOPER: &str = "ANKAN BERA";
pub const ORGANIZATION: &str = "ANKAN CORPORATION";
pub const LICENSE: &str = "MIT";
pub const IDENTIFIER: &str = "dev.ankanbera.berafall.windows";
pub const LLAMA_SERVER_PORT: u16 = 18080;
pub const HANDOVER_MESSAGE: &str = "ভাই, এটা তুমি নিজে করো, আমি করবো না।";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub active_model_id: String,
    pub model_path: String,
    pub mmproj_path: String,
    pub llama_server_path: String,
    pub cpu_threads: usize,
    pub context_size: u32,
    pub image_max_tokens: u32,
    pub capture_fps: u32,
    pub wake_word: String,
    pub wake_word_enabled: bool,
    pub stt_language: String,
    pub confirm_before_destructive: bool,
    pub confirm_before_print: bool,
    pub blocked_apps: Vec<String>,
    pub overlay_theme: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        let mut sys = System::new();
        sys.refresh_cpu_usage();
        let cores = sys.physical_core_count().unwrap_or(4).clamp(2, 16);
        // Leave 1 core free for DXGI capture + overlay animation on CPU-only PCs.
        let safe_threads = cores.saturating_sub(1).max(2);

        Self {
            active_model_id: "qwen3-vl-8b-instruct".to_string(),
            model_path: String::new(),
            mmproj_path: String::new(),
            llama_server_path: String::new(),
            cpu_threads: safe_threads,
            context_size: 4096,
            image_max_tokens: 512,
            capture_fps: 60,
            wake_word: "BeraFall".to_string(),
            wake_word_enabled: true,
            stt_language: "bn-BD".to_string(),
            confirm_before_destructive: true,
            confirm_before_print: true,
            blocked_apps: default_blocked_keywords(),
            overlay_theme: "sky-light".to_string(),
        }
    }
}

pub fn default_blocked_keywords() -> Vec<String> {
    vec![
        "bitwarden",
        "1password",
        "keepass",
        "lastpass",
        "dashlane",
        "phonepe",
        "google pay",
        "gpay",
        "paytm",
        "bhim",
        "netbanking",
        "sbi yono",
        "hdfc",
        "icici",
        "axis bank",
        "razorpay",
        "paypal",
        "metamask",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

pub fn data_dir() -> PathBuf {
    if let Some(proj) = ProjectDirs::from("dev", "ankanbera", "BeraFall") {
        let dir = proj.data_local_dir().to_path_buf();
        let _ = fs::create_dir_all(&dir);
        return dir;
    }
    let fallback = std::env::temp_dir().join("BeraFall");
    let _ = fs::create_dir_all(&fallback);
    fallback
}

pub fn models_dir() -> PathBuf {
    let dir = data_dir().join("models");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn settings_path() -> PathBuf {
    data_dir().join("settings.json")
}

pub fn load_settings() -> AppSettings {
    let path = settings_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(parsed) = serde_json::from_str::<AppSettings>(&raw) {
            return parsed;
        }
    }
    AppSettings::default()
}

pub fn save_settings(settings: &AppSettings) -> anyhow::Result<()> {
    let path = settings_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(settings)?;
    fs::write(path, json)?;
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    pub app_name: &'static str,
    pub developer: &'static str,
    pub organization: &'static str,
    pub license: &'static str,
    pub identifier: &'static str,
    pub total_ram_gb: f64,
    pub available_ram_gb: f64,
    pub logical_cpus: usize,
    pub physical_cores: usize,
    pub os_name: String,
    pub compute_mode: &'static str,
    pub models_dir: String,
}

pub fn collect_system_info() -> SystemInfo {
    let mut sys = System::new_all();
    sys.refresh_memory();
    let total_gb = sys.total_memory() as f64 / 1_073_741_824.0;
    let avail_gb = sys.available_memory() as f64 / 1_073_741_824.0;
    let physical = sys.physical_core_count().unwrap_or(4);
    let logical = sys.cpus().len();
    SystemInfo {
        app_name: APP_NAME,
        developer: DEVELOPER,
        organization: ORGANIZATION,
        license: LICENSE,
        identifier: IDENTIFIER,
        total_ram_gb: (total_gb * 10.0).round() / 10.0,
        available_ram_gb: (avail_gb * 10.0).round() / 10.0,
        logical_cpus: logical,
        physical_cores: physical,
        os_name: System::long_os_version().unwrap_or_else(|| std::env::consts::OS.to_string()),
        compute_mode: "CPU-only (llama-server -ngl 0)",
        models_dir: models_dir().to_string_lossy().to_string(),
    }
}
