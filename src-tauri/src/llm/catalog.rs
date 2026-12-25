use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelFileSpec {
    pub file_name: String,
    pub download_url: String,
    pub expected_sha256: String,
    pub approx_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopModelPackage {
    pub id: String,
    pub display_name: String,
    pub tier: String,
    pub license: String,
    pub recommended_ram_gb: u32,
    pub note: String,
    pub main_model: ModelFileSpec,
    pub mmproj: ModelFileSpec,
}

/// Verified Hugging Face GGUF catalog (live API queried 2026-12-25).
pub fn model_catalog() -> Vec<DesktopModelPackage> {
    vec![
        DesktopModelPackage {
            id: "qwen3-vl-8b-instruct".to_string(),
            display_name: "Qwen3-VL-8B-Instruct (Q4_K_M) + mmproj-Q8_0".to_string(),
            tier: "PRIMARY (16 GB RAM)".to_string(),
            license: "Apache-2.0".to_string(),
            recommended_ram_gb: 16,
            note: "অফিসিয়াল Qwen টপ পিক — UI grounding, OCR ও ডেস্কটপ কন্ট্রোলে সেরা; Q8_0 mmproj-এ ~407 MB সাশ্রয়।".to_string(),
            main_model: ModelFileSpec {
                file_name: "Qwen3VL-8B-Instruct-Q4_K_M.gguf".to_string(),
                download_url: "https://huggingface.co/Qwen/Qwen3-VL-8B-Instruct-GGUF/resolve/main/Qwen3VL-8B-Instruct-Q4_K_M.gguf".to_string(),
                expected_sha256: "67d1659bfe71b89d50b45a4ad1a9e5b997e5bb16ce5da66a6a6167abd569e9e2".to_string(),
                approx_bytes: 5_027_784_800,
            },
            mmproj: ModelFileSpec {
                file_name: "mmproj-Qwen3VL-8B-Instruct-Q8_0.gguf".to_string(),
                download_url: "https://huggingface.co/Qwen/Qwen3-VL-8B-Instruct-GGUF/resolve/main/mmproj-Qwen3VL-8B-Instruct-Q8_0.gguf".to_string(),
                expected_sha256: "c6ba85508d82f42590e6eb77d5340369ab6fecf107a7561d809523d8aa5f3bfd".to_string(),
                approx_bytes: 752_289_728,
            },
        },
        DesktopModelPackage {
            id: "qwen25-vl-7b-instruct".to_string(),
            display_name: "Qwen2.5-VL-7B-Instruct (Q4_K_M) + mmproj-Q8_0".to_string(),
            tier: "CLASSIC (16 GB RAM)".to_string(),
            license: "Apache-2.0".to_string(),
            recommended_ram_gb: 16,
            note: "পরীক্ষিত ggml-org বিল্ড — স্থিতিশীল ডেস্কটপ OCR ও কন্ট্রোল (মোট 5.54 GB)।".to_string(),
            main_model: ModelFileSpec {
                file_name: "Qwen2.5-VL-7B-Instruct-Q4_K_M.gguf".to_string(),
                download_url: "https://huggingface.co/ggml-org/Qwen2.5-VL-7B-Instruct-GGUF/resolve/main/Qwen2.5-VL-7B-Instruct-Q4_K_M.gguf".to_string(),
                expected_sha256: "9258bf05b12686d097ff3b6b18d968ab393649780aa2b3cd67fec43d50554392".to_string(),
                approx_bytes: 4_683_072_032,
            },
            mmproj: ModelFileSpec {
                file_name: "mmproj-Qwen2.5-VL-7B-Instruct-Q8_0.gguf".to_string(),
                download_url: "https://huggingface.co/ggml-org/Qwen2.5-VL-7B-Instruct-GGUF/resolve/main/mmproj-Qwen2.5-VL-7B-Instruct-Q8_0.gguf".to_string(),
                expected_sha256: "2ddb555391bae966e412deab9e07b58afa18bcc06930ba0f1c78a3695ab9e506".to_string(),
                approx_bytes: 853_119_712,
            },
        },
        DesktopModelPackage {
            id: "qwen35-4b-cpu-fast".to_string(),
            display_name: "Qwen3.5-4B (Q4_K_M) + mmproj-F16".to_string(),
            tier: "CPU FAST (8–16 GB RAM)".to_string(),
            license: "Apache-2.0".to_string(),
            recommended_ram_gb: 12,
            note: "GPU ছাড়া শুধু CPU-তে অনেক দ্রুত রেসপন্স (মোট 3.41 GB)।".to_string(),
            main_model: ModelFileSpec {
                file_name: "Qwen3.5-4B-Q4_K_M.gguf".to_string(),
                download_url: "https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/Qwen3.5-4B-Q4_K_M.gguf".to_string(),
                expected_sha256: "00fe7986ff5f6b463e62455821146049db6f9313603938a70800d1fb69ef11a4".to_string(),
                approx_bytes: 2_740_937_888,
            },
            mmproj: ModelFileSpec {
                file_name: "mmproj-Qwen3.5-4B-F16.gguf".to_string(),
                download_url: "https://huggingface.co/unsloth/Qwen3.5-4B-GGUF/resolve/main/mmproj-F16.gguf".to_string(),
                expected_sha256: "cd88edcf8d031894960bb0c9c5b9b7e1fea6ebee02b9f7ce925a00d12891f864".to_string(),
                approx_bytes: 672_423_616,
            },
        },
        DesktopModelPackage {
            id: "qwen3-vl-4b-cpu-fast".to_string(),
            display_name: "Qwen3-VL-4B-Instruct (Q4_K_M) + mmproj-F16".to_string(),
            tier: "CPU FAST (8–16 GB RAM)".to_string(),
            license: "Apache-2.0".to_string(),
            recommended_ram_gb: 12,
            note: "CPU-only পিসিতে UI কোঅর্ডিনেট ও OCR-এর দ্রুত বিকল্প (মোট 3.33 GB)।".to_string(),
            main_model: ModelFileSpec {
                file_name: "Qwen3-VL-4B-Instruct-Q4_K_M.gguf".to_string(),
                download_url: "https://huggingface.co/unsloth/Qwen3-VL-4B-Instruct-GGUF/resolve/main/Qwen3-VL-4B-Instruct-Q4_K_M.gguf".to_string(),
                expected_sha256: "d4dcd426bfba75752a312b266b80fec8136fbaca13c62d93b7ac41fa67f0492b".to_string(),
                approx_bytes: 2_497_282_336,
            },
            mmproj: ModelFileSpec {
                file_name: "mmproj-Qwen3-VL-4B-F16.gguf".to_string(),
                download_url: "https://huggingface.co/unsloth/Qwen3-VL-4B-Instruct-GGUF/resolve/main/mmproj-F16.gguf".to_string(),
                expected_sha256: "1b9f4e92f0fbda14d7d7b58baed86039b8a980fe503d9d6a9393f25c0028f1fc".to_string(),
                approx_bytes: 836_180_640,
            },
        },
        DesktopModelPackage {
            id: "qwen35-9b-pro".to_string(),
            display_name: "Qwen3.5-9B (Q4_K_M) + mmproj-F16".to_string(),
            tier: "PRO (16–24 GB RAM)".to_string(),
            license: "Apache-2.0".to_string(),
            recommended_ram_gb: 20,
            note: "সবচেয়ে শক্তিশালী এজেন্ট মডেল (মোট 6.60 GB; CPU-only হলে ধীর হতে পারে)।".to_string(),
            main_model: ModelFileSpec {
                file_name: "Qwen3.5-9B-Q4_K_M.gguf".to_string(),
                download_url: "https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/resolve/main/Qwen3.5-9B-Q4_K_M.gguf".to_string(),
                expected_sha256: "03b74727a860a56338e042c4420bb3f04b2fec5734175f4cb9fa853daf52b7e8".to_string(),
                approx_bytes: 5_680_522_464,
            },
            mmproj: ModelFileSpec {
                file_name: "mmproj-Qwen3.5-9B-F16.gguf".to_string(),
                download_url: "https://huggingface.co/unsloth/Qwen3.5-9B-GGUF/resolve/main/mmproj-F16.gguf".to_string(),
                expected_sha256: "f70dc3509053962b0d0d3ee8a7eacebf5d60aa560cad78254ae8698516ae029f".to_string(),
                approx_bytes: 918_166_080,
            },
        },
    ]
}
