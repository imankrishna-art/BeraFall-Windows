pub mod dxgi;

use serde::Serialize;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, RwLock,
};

#[derive(Debug, Clone)]
pub struct CapturedFrame {
    pub width: u32,
    pub height: u32,
    pub jpeg_bytes: Vec<u8>,
    pub luma_hash: u64,
    pub seq: u64,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptureStats {
    pub running: bool,
    pub width: u32,
    pub height: u32,
    pub target_fps: u32,
    pub measured_fps: f32,
    pub frames_captured: u64,
    pub backend: &'static str,
}

/// Shared 60 FPS live capture buffer updated by the DXGI Desktop Duplication thread.
pub struct LiveCaptureBuffer {
    pub latest: Arc<RwLock<Option<CapturedFrame>>>,
    pub running: Arc<AtomicBool>,
    pub stats: Arc<RwLock<CaptureStats>>,
}

impl LiveCaptureBuffer {
    pub fn new(target_fps: u32) -> Self {
        Self {
            latest: Arc::new(RwLock::new(None)),
            running: Arc::new(AtomicBool::new(false)),
            stats: Arc::new(RwLock::new(CaptureStats {
                running: false,
                width: 0,
                height: 0,
                target_fps,
                measured_fps: 0.0,
                frames_captured: 0,
                backend: if cfg!(target_os = "windows") {
                    "DXGI Desktop Duplication"
                } else {
                    "Unsupported OS (non-Windows stub)"
                },
            })),
        }
    }

    pub fn start(&self, target_fps: u32) {
        if self.running.swap(true, Ordering::SeqCst) {
            return;
        }
        dxgi::spawn_capture_thread(
            Arc::clone(&self.latest),
            Arc::clone(&self.running),
            Arc::clone(&self.stats),
            target_fps.clamp(5, 60),
        );
    }

    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
        if let Ok(mut st) = self.stats.write() {
            st.running = false;
            st.measured_fps = 0.0;
        }
    }

    pub fn latest_frame(&self) -> Option<CapturedFrame> {
        self.latest.read().ok().and_then(|g| g.clone())
    }

    pub fn stats(&self) -> CaptureStats {
        self.stats.read().map(|g| g.clone()).unwrap_or(CaptureStats {
            running: false,
            width: 0,
            height: 0,
            target_fps: 60,
            measured_fps: 0.0,
            frames_captured: 0,
            backend: "DXGI Desktop Duplication",
        })
    }
}
