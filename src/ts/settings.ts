import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";

interface AppSettings {
  activeModelId: string;
  modelPath: string;
  mmprojPath: string;
  llamaServerPath: string;
  cpuThreads: number;
  contextSize: number;
  imageMaxTokens: number;
  captureFps: number;
  wakeWord: string;
  wakeWordEnabled: boolean;
  sttLanguage: string;
  confirmBeforeDestructive: boolean;
  confirmBeforePrint: boolean;
  blockedApps: string[];
  overlayTheme: string;
}

interface ModelPackage {
  id: string;
  displayName: string;
  tier: string;
  license: string;
  recommendedRamGb: number;
  note: string;
  mainModel: { fileName: string; approxBytes: number };
  mmproj: { fileName: string; approxBytes: number };
}

interface SystemInfo {
  totalRamGb: number;
  availableRamGb: number;
  physicalCores: number;
  logicalCpus: number;
  computeMode: string;
}

interface DownloadProgress {
  fileName: string;
  downloadedBytes: number;
  totalBytes: number;
  phase: string;
}

interface CaptureStats {
  running: boolean;
  measuredFps: number;
  width: number;
  height: number;
  backend: string;
}

interface LlamaEngineInfo {
  found: boolean;
  source: string;
  path: string;
}

const statusBanner = document.getElementById("statusBanner") as HTMLDivElement;
const sysSummary = document.getElementById("sysSummary") as HTMLDivElement;
const llamaExeInput = document.getElementById("llamaExeInput") as HTMLInputElement;
const threadsInput = document.getElementById("threadsInput") as HTMLInputElement;
const modelPathInput = document.getElementById("modelPathInput") as HTMLInputElement;
const mmprojPathInput = document.getElementById("mmprojPathInput") as HTMLInputElement;
const wakeWordInput = document.getElementById("wakeWordInput") as HTMLInputElement;
const sttLangInput = document.getElementById("sttLangInput") as HTMLInputElement;
const wakeEnabledInput = document.getElementById("wakeEnabledInput") as HTMLInputElement;
const confirmDestructiveInput = document.getElementById("confirmDestructiveInput") as HTMLInputElement;
const confirmPrintInput = document.getElementById("confirmPrintInput") as HTMLInputElement;
const captureBadge = document.getElementById("captureBadge") as HTMLSpanElement;
const modelsList = document.getElementById("modelsList") as HTMLDivElement;

let currentSettings: AppSettings | null = null;

function showBanner(msg: string): void {
  statusBanner.textContent = msg;
  statusBanner.style.display = "block";
}

function fmtGb(bytes: number): string {
  return `${(bytes / 1_000_000_000).toFixed(2)} GB`;
}

function hydrateForm(s: AppSettings): void {
  currentSettings = s;
  llamaExeInput.value = s.llamaServerPath;
  threadsInput.value = String(s.cpuThreads);
  modelPathInput.value = s.modelPath;
  mmprojPathInput.value = s.mmprojPath;
  wakeWordInput.value = s.wakeWord;
  sttLangInput.value = s.sttLanguage;
  wakeEnabledInput.checked = s.wakeWordEnabled;
  confirmDestructiveInput.checked = s.confirmBeforeDestructive;
  confirmPrintInput.checked = s.confirmBeforePrint;
}

async function init(): Promise<void> {
  const [sys, settings, models, cap, engine] = await Promise.all([
    invoke<SystemInfo>("get_system_info"),
    invoke<AppSettings>("get_settings"),
    invoke<ModelPackage[]>("get_model_catalog"),
    invoke<CaptureStats>("get_capture_stats"),
    invoke<LlamaEngineInfo>("get_llama_engine_info")
  ]);

  sysSummary.innerHTML = `${sys.totalRamGb} GB RAM (${sys.availableRamGb} free)<br/>${sys.physicalCores}C/${sys.logicalCpus}T • ${sys.computeMode}`;
  const engineLabel = engine.found
    ? `llama-server: Ready (${engine.source})`
    : "llama-server: Not found (set override path)";
  captureBadge.textContent = cap.running
    ? `${engineLabel} • ${cap.backend}: ${cap.measuredFps} FPS (${cap.width}×${cap.height})`
    : `${engineLabel} • ${cap.backend}: idle`;

  hydrateForm(settings);

  modelsList.innerHTML = "";
  for (const m of models) {
    const row = document.createElement("div");
    row.className = "model-item";
    const totalGb = fmtGb(m.mainModel.approxBytes + m.mmproj.approxBytes);
    const info = document.createElement("div");
    info.innerHTML = `<strong>${m.displayName}</strong><small>${m.tier} • ${totalGb} • ${m.license}</small><small>${m.note}</small>`;
    const btn = document.createElement("button");
    btn.className = "btn";
    btn.textContent = "Download";
    btn.addEventListener("click", () => {
      showBanner(`${m.displayName} ডাউনলোড শুরু হচ্ছে (Resumable + SHA-256)...`);
      void invoke<AppSettings>("download_model_package", { modelId: m.id })
        .then((updated) => {
          hydrateForm(updated);
          showBanner(`ডাউনলোড ও SHA-256 ভেরিফাই সম্পন্ন: ${m.displayName}`);
        })
        .catch((e) => showBanner(`এরর: ${String(e)}`));
    });
    row.append(info, btn);
    modelsList.appendChild(row);
  }
}

document.getElementById("saveSettingsBtn")?.addEventListener("click", () => {
  if (!currentSettings) return;
  const updated: AppSettings = {
    ...currentSettings,
    llamaServerPath: llamaExeInput.value.trim(),
    cpuThreads: Math.max(2, Number(threadsInput.value) || 4),
    modelPath: modelPathInput.value.trim(),
    mmprojPath: mmprojPathInput.value.trim(),
    wakeWord: wakeWordInput.value.trim() || "BeraFall",
    sttLanguage: sttLangInput.value.trim() || "bn-BD",
    wakeWordEnabled: wakeEnabledInput.checked,
    confirmBeforeDestructive: confirmDestructiveInput.checked,
    confirmBeforePrint: confirmPrintInput.checked
  };
  void invoke<AppSettings>("save_settings", { settings: updated })
    .then((saved) => {
      hydrateForm(saved);
      showBanner("Settings সেভ হয়ে গেছে।");
    })
    .catch((e) => showBanner(`Save error: ${String(e)}`));
});

document.getElementById("startLlmBtn")?.addEventListener("click", () => {
  void invoke<{ message: string }>("start_local_llm")
    .then((res) => showBanner(res.message))
    .catch((e) => showBanner(String(e)));
});

document.getElementById("stopLlmBtn")?.addEventListener("click", () => {
  void invoke("stop_local_llm").then(() => showBanner("Local llama-server বন্ধ করা হয়েছে।"));
});

document.getElementById("browseModelBtn")?.addEventListener("click", () => {
  void open({
    multiple: false,
    filters: [{ name: "GGUF Model", extensions: ["gguf"] }]
  }).then((selected) => {
    if (typeof selected === "string") {
      modelPathInput.value = selected;
      showBanner(`সিলেক্ট করা হয়েছে: ${selected}`);
    }
  });
});

document.getElementById("scanCleanupBtn")?.addEventListener("click", () => {
  void invoke<{ fileCount: number; totalBytes: number }>("run_cleanup_scan").then((rep) => {
    const mb = (rep.totalBytes / 1_048_576).toFixed(1);
    showBanner(`PC Temp Scan: ${rep.fileCount}টা ফাইল (${mb} MB) — ডিলিট করতে Pill-এ “clean temp” লিখো (Confirm চাইবে)।`);
  });
});

void listen<DownloadProgress>("berafall://download", ({ payload }) => {
  const pct = payload.totalBytes > 0 ? Math.min(100, (payload.downloadedBytes / payload.totalBytes) * 100).toFixed(1) : "0";
  showBanner(`${payload.phase.toUpperCase()} — ${payload.fileName}: ${pct}%`);
});

void init();
