use crate::config::HANDOVER_MESSAGE;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SafetyVerdict {
    Allow,
    Confirm { reason: String, summary: String },
    Handover { reason: String, message: String },
}

const SENSITIVE_SCREEN_KEYWORDS: &[&str] = &[
    "captcha",
    "recaptcha",
    "hcaptcha",
    "turnstile",
    "verify you are human",
    "i am not a robot",
    "upi pin",
    "enter otp",
    "one-time password",
    "one time password",
    "enter cvv",
    "card number",
    "password",
    "passcode",
];

const DESTRUCTIVE_ACTION_VERBS: &[&str] = &[
    "delete",
    "remove",
    "erase",
    "format",
    "cleanup",
    "send",
    "submit order",
    "place order",
    "pay now",
    "checkout",
    "transfer",
    "call ",
    "ডিলিট",
    "মুছে",
    "পাঠাও",
    "অর্ডার",
    "পেমেন্ট",
    "কল",
];

/// Evaluates foreground window title & visible text against BeraFall hard safety policies.
pub fn check_screen_safety(window_title: &str, visible_text: &str, blocked_apps: &[String]) -> SafetyVerdict {
    let title_low = window_title.to_lowercase();
    for app in blocked_apps {
        let needle = app.trim().to_lowercase();
        if !needle.is_empty() && title_low.contains(&needle) {
            return SafetyVerdict::Handover {
                reason: format!("blocked_app:{needle}"),
                message: HANDOVER_MESSAGE.to_string(),
            };
        }
    }

    let combined = format!("{title_low} {}", visible_text.to_lowercase());
    for kw in SENSITIVE_SCREEN_KEYWORDS {
        if combined.contains(kw) {
            return SafetyVerdict::Handover {
                reason: format!("sensitive_screen:{kw}"),
                message: HANDOVER_MESSAGE.to_string(),
            };
        }
    }
    SafetyVerdict::Allow
}

/// Checks whether an action requires an explicit Confirm Pill before executing.
pub fn check_action_confirmation(
    action_kind: &str,
    label: &str,
    confirm_destructive: bool,
    confirm_print: bool,
) -> SafetyVerdict {
    let low_kind = action_kind.to_lowercase();
    let low_label = label.to_lowercase();

    if low_kind.contains("password") || low_label.contains("password") || low_label.contains("otp") || low_label.contains("upi") {
        return SafetyVerdict::Handover {
            reason: "sensitive_input".to_string(),
            message: HANDOVER_MESSAGE.to_string(),
        };
    }

    if confirm_destructive && (low_kind == "cleanup_delete" || low_kind == "delete" || DESTRUCTIVE_ACTION_VERBS.iter().any(|v| low_label.contains(v))) {
        return SafetyVerdict::Confirm {
            reason: "destructive_or_irreversible".to_string(),
            summary: format!("নিশ্চিত করবে? — {label}"),
        };
    }

    if confirm_print && (low_kind == "print" || low_label.contains("print") || low_label.contains("প্রিন্ট")) {
        return SafetyVerdict::Confirm {
            reason: "print_job".to_string(),
            summary: format!("প্রিন্ট পাঠানোর আগে নিশ্চিত করো: {label}"),
        };
    }

    SafetyVerdict::Allow
}
