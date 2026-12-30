<p align="center">
  <img src="assets/brand/vane-appicon-color.svg" width="88" height="88" alt="Vane Compass Cut logo" />
</p>

<h1 align="center">Vane</h1>

<p align="center">
  A fast, calm, privacy-focused Windows desktop browser built in Rust on the <strong>VaneOS → vEngine → vModulo</strong> architecture.
</p>

<p align="center">
  <a href="https://vane.vaneos.workers.dev"><img src="https://img.shields.io/badge/website-vane.vaneos.workers.dev-0A74FF" alt="Website" /></a>
  <a href="https://github.com/koiwaumare/vane/actions/workflows/ci.yml"><img src="https://github.com/koiwaumare/vane/actions/workflows/ci.yml/badge.svg" alt="CI" /></a>
  <a href="https://github.com/koiwaumare/vane/releases/latest"><img src="https://img.shields.io/badge/version-1.0.1-0A84FF" alt="Version 1.0.1" /></a>
  <img src="https://img.shields.io/badge/rust-2021-151D33" alt="Rust 2021" />
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0F172A" alt="Windows 10/11 x64" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-16A34A" alt="MIT License" /></a>
</p>

---

## Overview

Vane is a native Windows desktop browser crafted for focus, low overhead, and local-first privacy. It pairs a disciplined Rust shell (`eframe`/`egui` + Win32/DWM) with **WebView2** by default for full website compatibility, DRM playback, and MV3 extensions — while preserving an opt-in native **`vEngine` (CEF 158 OSR) + `VaneSDK v0.5.0`** backend inside the same workspace.

No telemetry. No mandatory accounts. Your tabs, bookmarks, folders, notes, captures, and vault stay on your machine.

## Highlights

| Area | What You Get |
| --- | --- |
| **Vertical Tabs & Hover Rail** | Compact vertical tab sidebar (`24 / 28 / 32px` density), `40px` collapsible hover rail, color-coded emoji folders, auto-scroll active tab tracking, and side-by-side **Split View** |
| **Surface Material Studio** | Switch live between **Liquid Glass**, **Windows Fluent**, **Opaque Matte**, and **Material You** in **Settings -> Appearance**, paired with **Obsidian-Graphite Hybrid** Dark Mode and automatic dark-luminance adaptation |
| **Capsule Search Bars & Quick Search** | Ultra-slim floating pill address bar (`38px`) and universal search launcher (`42px`, `Ctrl+Space`) with detached rounded suggestion sheets, real website favicons, and instant inline currency, unit, and math answers |
| **Vane Acoustics & Auto-PiP** | Unified Media + Acoustics dock, 2-stage mastering DSP (`24 Hz` subsonic HPF, glue compressor, `-1.0 dB` true-peak safety limiter), 10-band EQ, 3D spatial presets, boost up to 400%, real-time FFT spectrum, and automatic Picture-in-Picture on tab switch |
| **Vane Capture (`Ctrl+Shift+S`)** | Capture **Visible**, **Region** crop, or **Full Page** to `PNG`, `JPEG`, or `PDF` with a dedicated **`vane://captures`** gallery page |
| **Vane Shield & Security Defense** | Built-in ad and tracker blocking, element picker/zapper, encrypted DoH, transient user-activation pop-up blocking, abusive-experience guards, invisible overlay neutralizer, cross-origin iframe protection, default `rel="noopener noreferrer"`, and ephemeral **Vane Veil** private tabs |
| **MV3 Extensions** | Discover unpacked extensions in `extensions/`, inspect permissions, pin/toggle/update extensions, and install supported extensions from the web store |
| **Built-In Productivity Suite** | Local-only **Vane Notes** (`vane://notes`), **Vane PDF Studio** (`vane://pdf`), and **Vane Vault** (`vane://vault` with Windows DPAPI encryption + RFC 6238 TOTP 2FA) |

## Architecture

Vane is organized as a clean 6-crate Rust workspace:

| Crate | Role |
| --- | --- |
| `crates/vane-core` | Shared data models, atomic state persistence (`.tmp`/`.bak`), URL/command routing, folders, notes, shield rules, and vault crypto primitives |
| `crates/vane-sdk` | Modular `VaneSDK v0.5.0` platform layer (`net`, `dom`, `css`, `js`, `layout`, `media`, `hydrate`, `render`, `plugin`, `shield`) |
| `crates/vane-engine` | Browser backend orchestration (WebView2 default + opt-in CEF 158 OSR), `internal_pages` (`vane://*`), audio DSP & FFT visualizer, capture pipeline, suggestions, news, favicon cache, PDF tools, and encrypted vault store |
| `crates/vane-app` | Native Windows desktop shell (`Vane.exe`), `vElements` token system, `vMotion` spring animations, `Material Studio`, popovers, Settings window, and Win32/DWM integration |
| `crates/vane-worker` | Branded helper worker executable (`vEngineWorker.exe`) for the opt-in `vEngine` CEF 158 OSR backend |
| `crates/vane-setup` | Guided Windows installer executable (`VaneSetup.exe`) |

See [`DESIGN.md`](DESIGN.md), [`PRODUCT.md`](PRODUCT.md), and [`docs/VANE_SDK.md`](docs/VANE_SDK.md) for architecture and design details.

## Download & Verify

Visit the **[Vane Website](https://vane.vaneos.workers.dev)** or download **`Vane-v1.0.1-win64-setup.zip`** directly from [GitHub Releases](https://github.com/koiwaumare/vane/releases/latest) alongside `SHA256SUMS.txt`.

Extract the archive and run **`VaneSetup-1.0.1.exe`** to install Vane.

Verify your download in PowerShell:

```powershell
Get-FileHash .\Vane-v1.0.1-win64-setup.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

> **Windows SmartScreen note:** Current open-source releases are unsigned while Authenticode signing (via SignPath.io Foundation or Azure Trusted Signing) is being configured. Always verify the SHA-256 hash against the matching GitHub Release. If you prefer, you can build directly from source below.

## Building from Source

### Prerequisites

- **Windows 10/11 (x64)**
- **Rust** (stable toolchain, MSVC target)
- **Visual Studio Build Tools** (Desktop development with C++ / Windows SDK)
- **Microsoft Edge WebView2 Runtime** (preinstalled on Windows 11)

### Build, Test & Package

```powershell
# Run the workspace unit test suite
cargo test --workspace

# Build release binaries
cargo build --release -p vane-app -p vane-worker -p vane-setup

# Package into dist\ (clean Vane-Fresh, VaneSetup-<ver>.exe, and Vane-v<ver>-win64-setup.zip)
powershell -ExecutionPolicy Bypass -File scripts/package_release.ps1
```

Optional experimental `wgpu` rendering feature:

```powershell
cargo build --release -p vane-app --features wgpu-glass
```

## Keyboard Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+Space` | Open Universal Quick Search |
| `Ctrl+T` | New Tab |
| `Ctrl+Shift+N` | New Vane Veil (Private) Tab |
| `Ctrl+Shift+S` | Open Vane Capture |
| `Alt+P` | Toggle Picture-in-Picture |
| `Ctrl+H` | Open History |
| `Ctrl+J` | Open Downloads |
| `Ctrl+,` | Open Settings |
| `F12` | Toggle Developer Tools |
| `Esc` | Dismiss active popover, picker, or search |

## Security, Contributing & License

- **Security:** See [`SECURITY.md`](SECURITY.md) for responsible disclosure, local encryption details, and release integrity verification.
- **Contributing:** See [`CONTRIBUTING.md`](CONTRIBUTING.md) for setup, design guardrails, and PR expectations.
- **Third-Party Notices:** See [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) for attribution of bundled and runtime components.
- **License:** Released under the [MIT License](LICENSE).

---

<p align="center">
  Built by <strong>KOI</strong>
</p>
