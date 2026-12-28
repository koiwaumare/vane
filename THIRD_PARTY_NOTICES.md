# Third-Party Notices

Vane itself is licensed under the [MIT License](LICENSE). The components below remain subject to their respective upstream licenses and trademarks.

## Bundled Components

### uBlock Origin Lite (`extensions/ublock-origin-lite/`)
- **Project:** uBlock Origin Lite (uBOL)
- **License:** GNU General Public License v3.0 (GPLv3) — see [`extensions/ublock-origin-lite/LICENSE.txt`](extensions/ublock-origin-lite/LICENSE.txt) and [`extensions/ublock-origin-lite/README.md`](extensions/ublock-origin-lite/README.md).
- **Note:** Bundled as a separate unpacked MV3 browser extension loaded at runtime.

## Runtime Interoperability

- **Microsoft Edge WebView2 Runtime:** Used as the default OS-provided web rendering runtime on Windows (not redistributed inside this source repository).
- **Chromium Embedded Framework (CEF):** Optional opt-in runtime for the experimental `vEngine` backend (not redistributed inside this source repository).

## Rust Dependencies

Vane builds on open-source crates declared in [`Cargo.toml`](Cargo.toml) and [`Cargo.lock`](Cargo.lock), including `eframe`/`egui`, `wry`, `cef`, `serde`, `serde_json`, `url`, `cpal`, `rustfft`, `window-vibrancy`, `material-colors`, `zip`, and `windows-sys`. Each crate is governed by its respective license (MIT / Apache-2.0 / BSD).
