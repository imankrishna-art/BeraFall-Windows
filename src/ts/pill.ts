import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

type PillEvent =
  | { type: "status"; text: string; phase: string }
  | { type: "confirm"; id: string; summary: string; timeout_sec: number }
  | { type: "handover"; message: string }
  | { type: "reply"; text: string }
  | { type: "idle" };

interface SpeechRecognitionAlternativeLike {
  transcript: string;
}
interface SpeechRecognitionResultLike {
  0: SpeechRecognitionAlternativeLike;
  isFinal: boolean;
}
interface SpeechRecognitionEventLike {
  results: ArrayLike<SpeechRecognitionResultLike>;
}
interface SpeechRecognitionLike {
  lang: string;
  continuous: boolean;
  interimResults: boolean;
  onresult: ((ev: SpeechRecognitionEventLike) => void) | null;
  onerror: (() => void) | null;
  onend: (() => void) | null;
  start: () => void;
  stop: () => void;
}

const goalInput = document.getElementById("goalInput") as HTMLInputElement;
const statusText = document.getElementById("statusText") as HTMLSpanElement;
const modeBadge = document.getElementById("modeBadge") as HTMLSpanElement;
const micBtn = document.getElementById("micBtn") as HTMLButtonElement;
const stopBtn = document.getElementById("stopBtn") as HTMLButtonElement;
const settingsBtn = document.getElementById("settingsBtn") as HTMLButtonElement;
const confirmBar = document.getElementById("confirmBar") as HTMLDivElement;
const confirmSummary = document.getElementById("confirmSummary") as HTMLSpanElement;
const confirmTimerEl = document.getElementById("confirmTimer") as HTMLSpanElement;
const approveBtn = document.getElementById("approveBtn") as HTMLButtonElement;
const denyBtn = document.getElementById("denyBtn") as HTMLButtonElement;

let recognition: SpeechRecognitionLike | null = null;
let listening = false;
let confirmInterval = 0;
let confirmPaused = false;
let confirmLeft = 0;

function hideConfirm(): void {
  window.clearInterval(confirmInterval);
  confirmBar.style.display = "none";
}

function showConfirm(summary: string, timeoutSec: number): void {
  confirmSummary.textContent = summary;
  confirmLeft = timeoutSec;
  confirmTimerEl.textContent = String(confirmLeft);
  confirmBar.style.display = "flex";
  confirmPaused = false;
  window.clearInterval(confirmInterval);
  confirmInterval = window.setInterval(() => {
    if (confirmPaused) return;
    confirmLeft -= 1;
    confirmTimerEl.textContent = String(Math.max(0, confirmLeft));
    if (confirmLeft <= 0) {
      hideConfirm();
      void invoke("resolve_confirm", { approved: false });
    }
  }, 1000);
}

confirmBar.addEventListener("mouseenter", () => { confirmPaused = true; });
confirmBar.addEventListener("mouseleave", () => { confirmPaused = false; });

approveBtn.addEventListener("click", () => {
  hideConfirm();
  void invoke("resolve_confirm", { approved: true });
});
denyBtn.addEventListener("click", () => {
  hideConfirm();
  void invoke("resolve_confirm", { approved: false });
});

goalInput.addEventListener("keydown", (ev) => {
  if (ev.key === "Enter") {
    const val = goalInput.value.trim();
    if (!val) return;
    if (confirmBar.style.display === "flex") {
      hideConfirm();
      void invoke("resolve_confirm", { approved: true });
      return;
    }
    goalInput.value = "";
    statusText.textContent = "কাজ শুরু করছি...";
    void invoke("submit_goal", { goal: val });
  }
});

stopBtn.addEventListener("click", () => {
  hideConfirm();
  void invoke("stop_agent");
});

settingsBtn.addEventListener("click", () => {
  void invoke("open_settings_window");
});

function toggleVoice(): void {
  const win = window as unknown as {
    SpeechRecognition?: new () => SpeechRecognitionLike;
    webkitSpeechRecognition?: new () => SpeechRecognitionLike;
  };
  const Ctor = win.SpeechRecognition ?? win.webkitSpeechRecognition;
  if (!Ctor) {
    statusText.textContent = "Web Speech পাওয়া যায়নি — লিখে কমান্ড দাও।";
    return;
  }

  if (listening && recognition) {
    recognition.stop();
    listening = false;
    micBtn.classList.remove("listening");
    modeBadge.textContent = "Esc×2 Stop";
    return;
  }

  recognition = new Ctor();
  recognition.lang = "bn-BD";
  recognition.continuous = false;
  recognition.interimResults = false;
  listening = true;
  micBtn.classList.add("listening");
  statusText.textContent = "Listening...";
  modeBadge.textContent = "bn-BD Mic";

  recognition.onresult = (ev) => {
    const last = ev.results[ev.results.length - 1];
    const spoken = last?.[0]?.transcript?.trim() ?? "";
    if (!spoken) return;
    statusText.textContent = `“${spoken}”`;
    void invoke<boolean>("check_wake_word", { transcript: spoken }).then((hasWake) => {
      if (hasWake || spoken.length > 0) {
        void invoke("submit_goal", { goal: spoken });
      }
    });
  };
  recognition.onerror = () => {
    statusText.textContent = "Voice শোনা যায়নি — আবার চেষ্টা করো।";
  };
  recognition.onend = () => {
    listening = false;
    micBtn.classList.remove("listening");
    modeBadge.textContent = "Esc×2 Stop";
  };
  recognition.start();
}

micBtn.addEventListener("click", toggleVoice);

void listen<PillEvent>("berafall://pill", ({ payload }) => {
  switch (payload.type) {
    case "status":
      hideConfirm();
      statusText.textContent = payload.text;
      modeBadge.textContent = payload.phase;
      break;
    case "confirm":
      showConfirm(payload.summary, payload.timeout_sec);
      modeBadge.textContent = "Confirm";
      break;
    case "handover":
      hideConfirm();
      statusText.textContent = `⚠ ${payload.message}`;
      modeBadge.textContent = "Handover";
      break;
    case "reply":
      hideConfirm();
      statusText.textContent = payload.text;
      modeBadge.textContent = "Done";
      break;
    case "idle":
      hideConfirm();
      statusText.textContent = "রেডি — বলো “BeraFall” বা কাজ লেখো।";
      modeBadge.textContent = "Esc×2 Stop";
      break;
  }
});

void listen("berafall://focus-input", () => {
  goalInput.focus();
});
