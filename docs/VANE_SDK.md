# VaneSDK (`v0.4.1`) — Browser Platform SDK & `vEngine` CEF 158 Core

`crates/vane-sdk` + `crates/vane-engine::cef_osr` + `crates/vane-worker` power the **`VaneOS → vEngine → VaneSDK → vModulo`** stack.

**`v1.6.13` (`VaneSDK v0.4.1`)** tunes the **CEF 158.0.7 Windowless OSR** engine with **D3D11 GPU rasterization & hardware video decode**, **monitor-matched `60–144 Hz` frame pacing**, **word-aligned `u32` BGRA→RGBA swizzle + dirty-rect `set_partial` texture uploads** (zero per-frame 8 MB allocations), **kinetic inertial scrolling + sub-pixel trackpad glides**, **deduplicated mouse-move IPC**, **edge-to-edge HTML5 fullscreen**, **native clipboard/undo/redo**, and **Vane AI disabled by default**.

---

## Architecture (`v1.6.12` — `VaneSDK v0.4.0`)

| Layer | Crate / Module | Capabilities |
| --- | --- | --- |
| **`vEngine` Core (OSR)** | `vane_engine::cef_osr` | Windowless **CEF 158.0.7** (Blink + V8 + Skia + WebGL/WebGPU + VP9/AV1/Opus HTML5 video + Chrome DevTools) painted directly into `egui::TextureHandle` with popup compositing & DPR scaling |
| **Branded Subprocess** | `crates/vane-worker` (`vEngineWorker.exe`) | Dedicated renderer/GPU/network worker process carrying Vane's Concept B Compass Cut icon & PE version metadata (zero `msedgewebview2.exe` processes) |
| **`vShield` Pre-Socket** | `VaneResourceRequestHandler` | Intercepts requests in Rust **before Chromium opens a socket** (`ReturnValue::CANCEL`) — completely immune to Manifest V3 limits; feeds live Privacy Report counters |
| **`vAudio` Direct PCM DSP** | `VaneAudioHandler` + `audio_viz.rs` | Routes raw stereo PCM frames into `VaneAudioDspProcessor` (10-band RBJ biquad EQ, sub/tweeter shelves, preamp boost, stereo width, 380 µs binaural ITD crossfeed, tanh soft limiter) + zero-latency 32-band FFT visualizer. Automatically returns `0` when Flat or if WASAPI is unavailable so playback is never silenced |
| **Ephemeral Private Contexts** | `RequestContextSettings` | Empty `cache_path` + `persist_session_cookies: 0` for Private tabs (zero cookies/cache written to disk) |
| **Smart DRM Auto-Routing** | `backend::is_drm_only_host` | Runs YouTube, Google, GitHub, Figma, Discord, Gmail, etc. natively on **`vEngine` CEF 158 OSR**, routing *only* Widevine-locked hosts (Netflix/Spotify/Disney+/Prime Video/Max/Hulu/Apple TV+) to the on-demand Compatibility Host |
| **Pure-Rust `VaneSDK` Stack** | `crates/vane-sdk` | `net` (WinHTTP TLS 1.2/1.3, HTTP/2, Gzip/Deflate, DoH), `dom` (`vHTML5`), `css` (`vCSS`), `js` (`boa_engine`), `layout` (`taffy`), `media` (`image`/`zune-jpeg`/`resvg`), `hydrate`, `render`, `plugin` |

---

## Milestones

- **Milestone 1 (`v1.6.9`):** `VaneSDK v0.1.0` — pure-Rust `vNet`, `vHTML5`, `vCSS`, PNG/JPEG, forms & tables.
- **Milestone 2 (`v1.6.10`):** `VaneSDK v0.2.0` — `taffy` Flex/Grid, `resvg` SVG, WebP/GIF, SPA hydration.
- **Milestone 3 (`v1.6.11`):** `VaneSDK v0.3.0` — embedded **`boa_engine 0.20`** as `vJS` + interactive REPL drawer.
- **Milestone 4 (`v1.6.12`):** `VaneSDK v0.4.0` — **real `vEngine` CEF 158 Windowless OSR core**, branded **`vEngineWorker.exe`**, pre-socket **`vShield`**, direct PCM **`vAudio` DSP**, and smart DRM auto-routing.

---

Made by **koiwaumare**.
