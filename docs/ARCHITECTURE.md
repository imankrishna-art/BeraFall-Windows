# BeraFall for Windows — Clean-Room Architecture

- **Developer:** ANKAN BERA
- **Organization:** ANKAN CORPORATION
- **License:** MIT Open Source
- **Stack:** Tauri v2 + Rust + TypeScript + Vite (multi-page)

## Windows & Overlay Lifecycle
1. `splash.html` (`360×440`, frameless, centered) displays the BeraFall emblem, `BeraFall`, `Developed By ANKAN`, `ANKAN CORPORATION`, and `Loading...`.
2. On completion, Rust calls `finish_splash`:
   - Sizes `overlay.html` to the full primary monitor and applies `WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` + **`WDA_EXCLUDEFROMCAPTURE`**.
   - Positions `pill.html` at top-center and applies **`WDA_EXCLUDEFROMCAPTURE`**.
   - Starts the **DXGI Desktop Duplication** capture thread targeting `60 FPS` (downsampled 8×8 luma diff avoids redundant CPU JPEG encoding on static frames).
   - Hides `splash.html`.

## Autonomous Execution Pipeline
```text
Goal (Voice / Pill)
  -> SafetyGuard (Blocked Apps + Sensitive Screen Keywords)
  -> Deterministic Bootstrap (Photoshop/Word/Excel/Chrome/Temp Scan)
     OR Local llama-server (127.0.0.1:18080, CPU-only -ngl 0, Qwen3-VL-8B / 2.5-VL-7B / 4B)
  -> Action Confirm Gate (Delete / Send / Call / Order / Print / Cleanup)
  -> Smooth Cubic-Bezier SendInput + Synced Sky Blue Overlay Cursor/Halo/Ripples
  -> Human Override Watcher ("Your Mouse Wins" + Esc×2)
  -> Concise Bengali Pill Reply ("ভাই, হয়ে গেছে...")
```
