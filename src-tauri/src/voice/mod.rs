use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoiceStatus {
    pub wake_word: String,
    pub language: String,
    pub mode: &'static str,
    pub note: String,
}

/// 2-layer Wake Word metadata:
/// Layer 1: Low-CPU local energy/VAD gate.
/// Layer 2: Wake phrase match (default "BeraFall"; customizable e.g. "Nova", "Jarvis", "Bera").
/// In v0.1.0 Web Speech (`bn-BD` / `bn-IN`) handles live transcript in the pill window;
/// plug in local whisper.cpp / sherpa-onnx here for 100% offline STT.
pub fn voice_status(wake_word: &str, language: &str) -> VoiceStatus {
    VoiceStatus {
        wake_word: wake_word.to_string(),
        language: language.to_string(),
        mode: "Hybrid VAD + Wake Word (Customizable)",
        note: "অন্য কোনো কথা রেকর্ড বা সার্ভারে পাঠানো হয় না; শুধু Wake Word শুনলেই Command নেওয়া হয়।".to_string(),
    }
}

pub fn matches_wake_word(transcript: &str, wake_word: &str) -> bool {
    let t = transcript.trim().to_lowercase();
    let w = wake_word.trim().to_lowercase();
    if w.is_empty() {
        return false;
    }
    t.contains(&w) || (w == "berafall" && (t.contains("bera fall") || t.contains("বেরা ফল") || t.contains("বেরাফল")))
}
