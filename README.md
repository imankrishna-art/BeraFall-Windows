# BeraFall for Windows

**Autonomous Local-First Desktop Task Manager** — Clean-room MIT Open Source built with **Tauri v2 + Rust**.

- **Developer:** ANKAN BERA
- **Organization:** ANKAN CORPORATION
- **Identifier:** `dev.ankanbera.berafall.windows`
- **License:** MIT

## Highlights
- **Windows Setup.exe (NSIS)** — Installs per-user with Desktop & Start Menu shortcuts (no forced UAC prompt).
- **Center Splash Popup** — Frameless compact popup showing the BeraFall emblem, `BeraFall`, `Developed By ANKAN`, `ANKAN CORPORATION`, and a smooth `Loading...` bar before launching the overlay.
- **Visual Glowing Sky Blue (`#2196F3`) Cursor & Overlay** — Transparent click-through fullscreen layer excluded from screen capture (`WDA_EXCLUDEFROMCAPTURE`). Idle pointer rests inside the corner BeraFall orb; during tasks it glides smoothly along cubic-bezier curves with halo, click ripples, bounding boxes, and micro-labels.
- **All Task Manager Pill (Not a Chatbot)** — Compact White + Sky Blue floating pill (`Ctrl+Space` quick command, voice waveform, concise Bengali status/reply, Confirm Pill with countdown & hover-to-pause, emergency stop `Esc × 2`).
- **DXGI Desktop Duplication (60 FPS Local Capture)** — Continuous local frame ring buffer with downsampled luma diffing. Only changed/latest frames are sent to the local model.
- **100% Local LLM (`llama-server` CPU-Optimized, 16 GB RAM)** — Default: `Qwen3-VL-8B-Instruct Q4_K_M + mmproj-Q8_0` (`5.78 GB`), plus `Qwen2.5-VL-7B-Instruct` (`5.54 GB`), `Qwen3.5-4B` (`3.41 GB` fast CPU), `Qwen3-VL-4B-Instruct` (`3.33 GB` fast CPU), and `Qwen3.5-9B` (`6.60 GB`). All verified against the Hugging Face API (`2026-12-25`).
- **Autonomous High-Level Planning & Task Adapters** — Photoshop, Word, Excel, Chrome, and safe `%TEMP%` PC Cleanup (confirmation required before deletion).
- **Hard Safety Rules** — Never reads/types password fields, stops on UPI/Banking/Password Manager apps, never reads OTP/CAPTCHA (`"ভাই, এটা তুমি নিজে করো, আমি করবো না।"`), requires confirmation for Send/Delete/Call/Order/Print/Cleanup, and instant human override (`"Your Mouse Wins"` + `Esc × 2`).
- **Wake Word & Bengali Voice** — Default wake word `"BeraFall"`, customizable (`"Nova"`, `"Jarvis"`, `"Bera"`, etc.).

## Build (Windows)
```powershell
pnpm install
pnpm build
pnpm tauri build
```
Output NSIS installer: `src-tauri/target/release/bundle/nsis/BeraFall_*_x64-setup.exe`

GitHub Actions workflow: `.github/workflows/build-windows.yml` builds the installer automatically on `windows-latest`.

> **Note:** On CPU-only 16 GB RAM PCs, DXGI screen capture & overlay animation run at 60 FPS while each 7B–8B VLM reasoning step takes ~3–10s. Choose `Qwen3.5-4B` or `Qwen3-VL-4B` in Settings for faster CPU responses.
