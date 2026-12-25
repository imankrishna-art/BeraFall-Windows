import { invoke } from "@tauri-apps/api/core";

const bar = document.getElementById("progressBar") as HTMLDivElement;
const label = document.getElementById("loadingText") as HTMLSpanElement;

function step(pct: number, text: string): Promise<void> {
  bar.style.width = `${pct}%`;
  label.textContent = text;
  return new Promise((r) => window.setTimeout(r, 420));
}

async function boot(): Promise<void> {
  try {
    await step(28, "Initializing BeraFall Core...");
    await invoke("get_system_info");
    await step(58, "Preparing Sky Blue Overlay & Safety Guard...");
    await invoke("get_settings");
    await step(84, "Starting DXGI 60 FPS Stream...");
    await step(100, "Ready!");
    await invoke("finish_splash");
  } catch (err) {
    label.textContent = `Error: ${String(err)}`;
  }
}

void boot();
