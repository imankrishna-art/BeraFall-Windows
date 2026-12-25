use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupScanReport {
    pub paths: Vec<String>,
    pub file_count: usize,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CleanupResult {
    pub deleted_files: usize,
    pub skipped_files: usize,
    pub freed_bytes: u64,
}

fn safe_temp_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    let temp = std::env::temp_dir();
    if temp.exists() {
        roots.push(temp);
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let p = PathBuf::from(local).join("Temp");
            if p.exists() && !roots.contains(&p) {
                roots.push(p);
            }
        }
    }
    roots
}

/// Scans ONLY safe temporary directories (never Documents, Desktop, Downloads, or System32).
pub fn scan_temp_files() -> CleanupScanReport {
    let mut file_count = 0usize;
    let mut total_bytes = 0u64;
    let mut paths = Vec::new();

    for root in safe_temp_roots() {
        for entry in WalkDir::new(&root).max_depth(4).into_iter().flatten() {
            if entry.file_type().is_file() {
                if let Ok(meta) = entry.metadata() {
                    total_bytes += meta.len();
                    file_count += 1;
                    paths.push(entry.path().to_string_lossy().to_string());
                }
            }
        }
    }

    CleanupScanReport {
        paths,
        file_count,
        total_bytes,
    }
}

/// Deletes scanned temp files — MUST only be called after explicit user Confirm Pill approval.
pub fn delete_temp_files(report: &CleanupScanReport) -> CleanupResult {
    let mut deleted_files = 0usize;
    let mut skipped_files = 0usize;
    let mut freed_bytes = 0u64;

    for p in &report.paths {
        let size = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
        match fs::remove_file(p) {
            Ok(()) => {
                deleted_files += 1;
                freed_bytes += size;
            }
            Err(_) => {
                skipped_files += 1;
            }
        }
    }

    CleanupResult {
        deleted_files,
        skipped_files,
        freed_bytes,
    }
}
