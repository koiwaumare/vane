# Vane

Vane is a lightweight, privacy-focused Windows desktop web browser written in Rust on the modular **VaneOS -> vEngine -> vModulo** architecture.

By default, Vane renders webpages on the OS **WebView2** runtime for broad website compatibility, DRM playback, and MV3 extensions, while keeping an opt-in native **`vEngine` (CEF 158 OSR) + `VaneSDK v0.5.0`** backend ready in the same workspace.

## Core Capabilities

- **Vertical Tabs, Hover Rail & Split View:** Compact vertical tab sidebar (`24 / 28 / 32px` density), `40px` collapsible hover rail with responsive window controls, color-coded emoji folders, and side-by-side Split View.
- **Capsule Search Bars & Quick Search (`Ctrl+Space`):** Ultra-slim floating pill address bar and universal search launcher with detached suggestion sheets, real website favicons, and instant inline unit, currency, and math answers.
- **Vane Shield & Security Defense:** Built-in ad and tracker blocker with element picker/zapper, encrypted DoH options, transient user-activation pop-up blocking, abusive-experience guards, invisible overlay neutralizer, cross-origin iframe redirect guards, default `rel="noopener noreferrer"`, and private **Vane Veil** tabs.
- **MV3 Extension Support:** Discovers unpacked extensions in `extensions/`, validates `manifest.json`, supports permission review, staging, pinning, updates, and optional Chrome Web Store installation.
- **Vane Acoustics & Auto-PiP:** Integrated media dock with 3D spatial DSP (`24 Hz` subsonic high-pass filter, glue compressor, `-1.0 dB` true-peak safety limiter), 10-band EQ, real-time FFT spectrum visualization, volume boost up to 400%, and automatic Picture-in-Picture on tab switch.
- **Vane Capture (`Ctrl+Shift+S`):** Capture visible viewport, interactive region crop, or full page to `PNG`, `JPEG`, or `PDF` and browse captures inside `vane://captures`.
- **Built-In Productivity Suite:** Local-only **Vane Notes** (`vane://notes`), **Vane PDF Studio** (`vane://pdf`), and **Vane Vault** (`vane://vault` with Windows DPAPI encryption and RFC 6238 TOTP 2FA).
- **Zero Telemetry & Atomic Persistence:** Session state, bookmarks, folders, history, and preferences save locally with atomic `.tmp`/`.bak` writes and schema guards.

## Non-Goals

- Collecting user telemetry or monetizing browsing history.
- Forcing cloud accounts for bookmarks, notes, or vault credentials.
- Supporting non-Windows targets in the `v1.6.x` desktop shell.
