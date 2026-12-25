use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedAction {
    pub action: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub w: f64,
    #[serde(default)]
    pub h: f64,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub keys: Vec<String>,
    #[serde(default)]
    pub delta: i32,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub message: String,
}

/// Fast deterministic app/task template routing so common tasks react immediately even on CPU-only PCs.
pub fn quick_bootstrap_action(goal: &str) -> Option<PlannedAction> {
    let g = goal.to_lowercase();

    if g.contains("থামো") || g.contains("stop") || g.contains("cancel") {
        return Some(PlannedAction {
            action: "done".to_string(),
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            text: String::new(),
            keys: vec![],
            delta: 0,
            label: String::new(),
            message: "থামানো হয়েছে।".to_string(),
        });
    }

    if g.contains("clean") || g.contains("cleanup") || g.contains("temp") || g.contains("cache") || g.contains("ক্লিন") || g.contains("ক্যাশ") {
        return Some(PlannedAction {
            action: "cleanup_scan".to_string(),
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
            text: String::new(),
            keys: vec![],
            delta: 0,
            label: "PC Temp/Cache স্ক্যান".to_string(),
            message: String::new(),
        });
    }

    for (keywords, app_key, app_label) in [
        (&["photoshop", "ফটোশপ"][..], "photoshop", "Photoshop"),
        (&["word", "ওয়ার্ড"][..], "word", "Word"),
        (&["excel", "এক্সেল", "sheet"][..], "excel", "Excel"),
        (&["chrome", "ক্রোম", "browser"][..], "chrome", "Chrome"),
    ] {
        if keywords.iter().any(|k| g.contains(k)) {
            return Some(PlannedAction {
                action: "open_app".to_string(),
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
                text: app_key.to_string(),
                keys: vec![],
                delta: 0,
                label: format!("{app_label} খুলছি..."),
                message: String::new(),
            });
        }
    }

    None
}

/// Extracts the first JSON object from a local LLM reply.
pub fn parse_action_json(raw: &str) -> Option<PlannedAction> {
    let start = raw.find('{')?;
    let end = raw.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str::<PlannedAction>(&raw[start..=end]).ok()
}
