import { listen } from "@tauri-apps/api/event";

type OverlayEvent =
  | { kind: "cursor_move"; x: number; y: number; duration_ms: number; state: string; label?: string | null }
  | { kind: "cursor_idle" }
  | { kind: "click_ripple"; x: number; y: number; button: string }
  | { kind: "highlight_box"; x: number; y: number; width: number; height: number; label?: string | null }
  | { kind: "clear_highlights" }
  | { kind: "key_hud"; text: string }
  | { kind: "handover_flash"; message: string };

const cursorEl = document.getElementById("aiCursor") as HTMLDivElement;
const haloEl = document.getElementById("cursorHalo") as HTMLDivElement;
const arrowEl = document.getElementById("cursorArrow") as unknown as SVGSVGElement;
const labelEl = document.getElementById("cursorLabel") as HTMLDivElement;
const orbEl = document.getElementById("homeOrb") as HTMLDivElement;
const highlightsLayer = document.getElementById("highlightsLayer") as HTMLDivElement;
const keyHud = document.getElementById("keyHud") as HTMLDivElement;
const handoverBanner = document.getElementById("handoverBanner") as HTMLDivElement;

let curX = window.innerWidth - 55;
let curY = window.innerHeight - 55;
let animRaf = 0;
let hudTimer = 0;
let handoverTimer = 0;

function homePoint(): { x: number; y: number } {
  return { x: window.innerWidth - 55, y: window.innerHeight - 55 };
}

function renderCursor(x: number, y: number): void {
  cursorEl.style.transform = `translate3d(${x.toFixed(1)}px, ${y.toFixed(1)}px, 0)`;
}

function spawnTrail(x: number, y: number): void {
  const dot = document.createElement("div");
  dot.className = "trail-dot";
  dot.style.left = `${x - 4}px`;
  dot.style.top = `${y - 4}px`;
  document.body.appendChild(dot);
  window.setTimeout(() => dot.remove(), 380);
}

function animateCursorTo(targetX: number, targetY: number, durationMs: number, state: string, label?: string | null): void {
  window.cancelAnimationFrame(animRaf);
  const startX = curX;
  const startY = curY;
  const start = performance.now();
  let lastTrail = 0;

  // Slightly curved cubic arc for smooth human-like flight from logo orb to target.
  const ctrlX = (startX + targetX) / 2 + (startY > targetY ? -38 : 38);
  const ctrlY = (startY + targetY) / 2 - 28;

  const isIdle = state === "idle";
  orbEl.classList.toggle("docked", isIdle);
  haloEl.classList.toggle("idle", isIdle);
  haloEl.classList.toggle("locking", state === "locking");
  arrowEl.classList.toggle("idle", isIdle);

  if (label) {
    labelEl.textContent = label;
    labelEl.style.display = "block";
  } else {
    labelEl.style.display = "none";
  }

  function frame(now: number): void {
    const rawT = Math.min(1, (now - start) / Math.max(80, durationMs));
    const t = rawT < 0.5 ? 4 * rawT * rawT * rawT : 1 - Math.pow(-2 * rawT + 2, 3) / 2;
    const inv = 1 - t;
    curX = inv * inv * startX + 2 * inv * t * ctrlX + t * t * targetX;
    curY = inv * inv * startY + 2 * inv * t * ctrlY + t * t * targetY;
    renderCursor(curX, curY);

    if (!isIdle && now - lastTrail > 36) {
      lastTrail = now;
      spawnTrail(curX, curY);
    }

    if (rawT < 1) {
      animRaf = window.requestAnimationFrame(frame);
    }
  }

  animRaf = window.requestAnimationFrame(frame);
}

renderCursor(curX, curY);

void listen<OverlayEvent>("berafall://overlay", ({ payload }) => {
  switch (payload.kind) {
    case "cursor_move":
      animateCursorTo(payload.x, payload.y, payload.duration_ms, payload.state, payload.label);
      break;
    case "cursor_idle": {
      const home = homePoint();
      animateCursorTo(home.x, home.y, 420, "idle", null);
      break;
    }
    case "click_ripple": {
      const ring = document.createElement("div");
      ring.className = "click-ripple";
      ring.style.left = `${payload.x}px`;
      ring.style.top = `${payload.y}px`;
      document.body.appendChild(ring);
      window.setTimeout(() => ring.remove(), 560);
      break;
    }
    case "highlight_box": {
      highlightsLayer.innerHTML = "";
      const box = document.createElement("div");
      box.className = "highlight-box";
      box.style.left = `${payload.x}px`;
      box.style.top = `${payload.y}px`;
      box.style.width = `${payload.width}px`;
      box.style.height = `${payload.height}px`;
      if (payload.label) {
        const tag = document.createElement("div");
        tag.className = "highlight-tag";
        tag.textContent = payload.label;
        box.appendChild(tag);
      }
      highlightsLayer.appendChild(box);
      break;
    }
    case "clear_highlights":
      highlightsLayer.innerHTML = "";
      break;
    case "key_hud":
      keyHud.textContent = payload.text;
      keyHud.style.opacity = "1";
      window.clearTimeout(hudTimer);
      hudTimer = window.setTimeout(() => {
        keyHud.style.opacity = "0";
      }, 1500);
      break;
    case "handover_flash":
      handoverBanner.textContent = `⚠ ${payload.message}`;
      handoverBanner.style.display = "block";
      window.clearTimeout(handoverTimer);
      handoverTimer = window.setTimeout(() => {
        handoverBanner.style.display = "none";
      }, 5000);
      break;
  }
});
