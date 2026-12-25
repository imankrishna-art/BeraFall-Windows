use crate::config::{AppSettings, LLAMA_SERVER_PORT};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::Serialize;
use serde_json::{json, Value};
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use tokio::process::{Child, Command};
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmStatus {
    pub running: bool,
    pub endpoint: String,
    pub model_path: String,
    pub mmproj_path: String,
    pub threads: usize,
    pub message: String,
}

/// Manages a local CPU-optimized `llama-server.exe` process on `127.0.0.1:18080`.
/// Zero cloud calls — 100% local loopback inference.
pub struct LlamaServerManager {
    child: Arc<Mutex<Option<Child>>>,
    client: reqwest::Client,
}

impl LlamaServerManager {
    pub fn new() -> Self {
        Self {
            child: Arc::new(Mutex::new(None)),
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(90))
                .build()
                .expect("http client"),
        }
    }

    pub async fn start(&self, settings: &AppSettings) -> anyhow::Result<LlmStatus> {
        self.stop().await;

        let exe = if !settings.llama_server_path.trim().is_empty() {
            settings.llama_server_path.clone()
        } else {
            "llama-server.exe".to_string()
        };

        if settings.model_path.trim().is_empty() || !Path::new(&settings.model_path).exists() {
            anyhow::bail!("মডেল ফাইল সিলেক্ট করা হয়নি — Settings → Model Manager থেকে ডাউনলোড বা সিলেক্ট করো।");
        }

        let mut cmd = Command::new(&exe);
        cmd.arg("-m")
            .arg(&settings.model_path)
            .arg("--host")
            .arg("127.0.0.1")
            .arg("--port")
            .arg(LLAMA_SERVER_PORT.to_string())
            .arg("-ngl")
            .arg("0") // CPU-only 16 GB RAM profile
            .arg("--threads")
            .arg(settings.cpu_threads.max(2).to_string())
            .arg("-c")
            .arg(settings.context_size.clamp(1024, 8192).to_string())
            .arg("--image-max-tokens")
            .arg(settings.image_max_tokens.clamp(128, 1024).to_string())
            .arg("--jinja")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .kill_on_drop(true);

        #[cfg(target_os = "windows")]
        {
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }

        if !settings.mmproj_path.trim().is_empty() && Path::new(&settings.mmproj_path).exists() {
            cmd.arg("--mmproj").arg(&settings.mmproj_path);
        }

        let child = cmd
            .spawn()
            .map_err(|e| anyhow::anyhow!("llama-server.exe চালু হয়নি ({e}) — Settings-এ সঠিক path দাও।"))?;

        *self.child.lock().await = Some(child);

        // Wait briefly for health endpoint (non-blocking if still loading weights into RAM).
        Ok(LlmStatus {
            running: true,
            endpoint: format!("http://127.0.0.1:{LLAMA_SERVER_PORT}"),
            model_path: settings.model_path.clone(),
            mmproj_path: settings.mmproj_path.clone(),
            threads: settings.cpu_threads,
            message: "Local llama-server চালু হয়েছে (100% offline, CPU-only)".to_string(),
        })
    }

    pub async fn stop(&self) {
        if let Some(mut child) = self.child.lock().await.take() {
            let _ = child.kill().await;
        }
    }

    pub async fn is_healthy(&self) -> bool {
        let url = format!("http://127.0.0.1:{LLAMA_SERVER_PORT}/health");
        self.client
            .get(&url)
            .timeout(std::time::Duration::from_secs(2))
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }

    /// Sends one multimodal frame + task prompt to local `llama-server` and returns raw JSON text.
    pub async fn decide_next_action(
        &self,
        goal: &str,
        step_history: &[String],
        window_title: &str,
        jpeg_frame: Option<&[u8]>,
    ) -> anyhow::Result<String> {
        let system_prompt = concat!(
            "You are BeraFall, an autonomous Windows desktop task manager (NOT a chatbot). ",
            "Never ask follow-up questions. Decide the single best next JSON action only:\n",
            "{\"action\":\"open_app\"|\"click\"|\"double_click\"|\"right_click\"|\"type\"|\"hotkey\"|\"scroll\"|\"highlight\"|\"cleanup_scan\"|\"handover\"|\"done\",",
            "\"x\":0,\"y\":0,\"w\":0,\"h\":0,\"text\":\"\",\"keys\":[],\"delta\":0,\"label\":\"\",\"message\":\"\"}\n",
            "Coordinates are normalized 0..1000. If you see CAPTCHA/Verify You Are Human/UPI PIN/OTP/Password field, output {\"action\":\"handover\",\"message\":\"ভাই, এটা তুমি নিজে করো, আমি করবো না।\"}."
        );

        let user_text = format!(
            "Goal: {goal}\nActive window: {window_title}\nRecent steps: {}",
            if step_history.is_empty() {
                "none".to_string()
            } else {
                step_history.join(" -> ")
            }
        );

        let mut content = vec![json!({ "type": "text", "text": user_text })];
        if let Some(jpeg) = jpeg_frame {
            let data_url = format!("data:image/jpeg;base64,{}", B64.encode(jpeg));
            content.push(json!({
                "type": "image_url",
                "image_url": { "url": data_url }
            }));
        }

        let body = json!({
            "temperature": 0.15,
            "max_tokens": 220,
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": content }
            ]
        });

        let url = format!("http://127.0.0.1:{LLAMA_SERVER_PORT}/v1/chat/completions");
        let resp = self.client.post(&url).json(&body).send().await?;
        if !resp.status().is_success() {
            anyhow::bail!("llama-server HTTP {}", resp.status());
        }
        let val: Value = resp.json().await?;
        let text = val["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_string();
        Ok(text)
    }
}
