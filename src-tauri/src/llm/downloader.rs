use crate::config::models_dir;
use crate::llm::catalog::ModelFileSpec;
use futures_util::StreamExt;
use reqwest::header::RANGE;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter};
use tokio::fs::{self, OpenOptions};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub file_name: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub phase: String,
}

/// Resumable HTTP Range downloader with SHA-256 verification.
pub async fn download_and_verify(
    app: &AppHandle,
    spec: &ModelFileSpec,
) -> anyhow::Result<PathBuf> {
    let dir = models_dir();
    let final_path = dir.join(&spec.file_name);
    let part_path = dir.join(format!("{}.part", spec.file_name));

    if final_path.exists() {
        let _ = app.emit(
            "berafall://download",
            DownloadProgress {
                file_name: spec.file_name.clone(),
                downloaded_bytes: spec.approx_bytes,
                total_bytes: spec.approx_bytes,
                phase: "verifying".to_string(),
            },
        );
        if verify_sha256(&final_path, &spec.expected_sha256).await? {
            return Ok(final_path);
        }
        let _ = fs::remove_file(&final_path).await;
    }

    let existing_len = fs::metadata(&part_path).await.map(|m| m.len()).unwrap_or(0);
    let client = reqwest::Client::builder()
        .user_agent("BeraFall-Windows/0.1 (ANKAN CORPORATION)")
        .build()?;

    let mut req = client.get(&spec.download_url);
    if existing_len > 0 {
        req = req.header(RANGE, format!("bytes={existing_len}-"));
    }

    let resp = req.send().await?;
    let is_partial = resp.status() == reqwest::StatusCode::PARTIAL_CONTENT;
    if !resp.status().is_success() && !is_partial {
        anyhow::bail!("ডাউনলোড ব্যর্থ: HTTP {}", resp.status());
    }

    let mut downloaded = if is_partial { existing_len } else { 0 };
    let total = spec.approx_bytes;

    let mut file = if is_partial {
        OpenOptions::new().append(true).open(&part_path).await?
    } else {
        OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&part_path)
            .await?
    };

    let mut stream = resp.bytes_stream();
    let mut last_emit = 0u64;
    while let Some(chunk) = stream.next().await {
        let bytes = chunk?;
        file.write_all(&bytes).await?;
        downloaded += bytes.len() as u64;
        if downloaded - last_emit >= 4 * 1024 * 1024 || downloaded >= total {
            last_emit = downloaded;
            let _ = app.emit(
                "berafall://download",
                DownloadProgress {
                    file_name: spec.file_name.clone(),
                    downloaded_bytes: downloaded,
                    total_bytes: total,
                    phase: "downloading".to_string(),
                },
            );
        }
    }
    file.flush().await?;
    drop(file);

    let _ = app.emit(
        "berafall://download",
        DownloadProgress {
            file_name: spec.file_name.clone(),
            downloaded_bytes: downloaded,
            total_bytes: total,
            phase: "verifying".to_string(),
        },
    );

    if !verify_sha256(&part_path, &spec.expected_sha256).await? {
        let _ = fs::remove_file(&part_path).await;
        anyhow::bail!("SHA-256 মেলেনি: {} — ফাইলটা পুনরায় ডাউনলোড করো।", spec.file_name);
    }

    fs::rename(&part_path, &final_path).await?;
    let _ = app.emit(
        "berafall://download",
        DownloadProgress {
            file_name: spec.file_name.clone(),
            downloaded_bytes: total,
            total_bytes: total,
            phase: "ready".to_string(),
        },
    );
    Ok(final_path)
}

async fn verify_sha256(path: &PathBuf, expected: &str) -> anyhow::Result<bool> {
    let mut file = fs::File::open(path).await?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1024 * 1024];
    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    let hex = hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    Ok(hex.eq_ignore_ascii_case(expected))
}
