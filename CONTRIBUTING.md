# Contributing to Vane

Thank you for your interest in contributing to Vane!

## Development Setup

1. Install **Rust** (stable toolchain, `x86_64-pc-windows-msvc`).
2. Install **Visual Studio Build Tools** with the Windows 10/11 SDK.
3. Ensure **Microsoft Edge WebView2 Runtime** is installed (included with Windows 11).

## Common Commands

```powershell
# Run all workspace unit tests
cargo test --workspace

# Build release executables
cargo build --release -p vane-app -p vane-worker

# Package into dist\Vane\
powershell -ExecutionPolicy Bypass -File scripts/package_release.ps1
```

## Workspace Structure

- `crates/vane-core`: Data models, state persistence, routing, shield rules, vault primitives.
- `crates/vane-sdk`: Modular platform SDK (`net`, `dom`, `css`, `js`, `layout`, `media`, `render`, `shield`).
- `crates/vane-engine`: Browser engine integration, internal `vane://` pages, audio DSP, capture pipeline, suggestions, news, PDF tools.
- `crates/vane-app`: Native desktop UI shell (`egui`/`eframe` + Win32/DWM).
- `crates/vane-worker`: Helper worker binary for the opt-in CEF OSR backend.

## UI & Engineering Guardrails

- Follow [`DESIGN.md`](DESIGN.md): `4pt`/`8pt` spacing rhythm, `VTypeScale` (`11 / 12 / 13 / 15 / 20`), `VRadius` (`6 / 8 / 12 / 16 / 999`), and `prefers-reduced-motion` support.
- Always keep `.with_transparent(false)` on Windows WGL `eframe` popups (use `crates/vane-app/src/popups.rs`, which applies native `DWMWCP_ROUND`).
- Keep compiler warnings at `0` on release builds and ensure `cargo test --workspace` passes before opening a pull request.
- Do not commit secrets, certificates (`.pfx`/`.key`), user profiles, local state JSON, or `dist/` artifacts.

## Submitting Pull Requests

1. Fork the repository and create a focused feature or fix branch.
2. Keep commits clean and descriptive.
3. Include a brief test summary in your pull request description (and screenshots for UI changes).
