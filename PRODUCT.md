# Vane

Vane is a lightweight Windows desktop web browser written in Rust. Its unified browser core (**Vane Engine**) runs every webpage and internal page on Microsoft Edge WebView2 (Chromium) so modern websites, logins, media, web apps, and unpacked Chromium extensions work reliably out of the box without engine switching.

## Core Capabilities

- **Single Reliable Web Engine:** Every web URL and `vane://` internal page renders on Microsoft Edge WebView2 (Chromium) managed by Vane's Rust engine (`vane-engine`). No manual engine switching and no degraded fallback renderer.
- **Unpacked Chromium Extensions (MV2/MV3):** Discovers unpacked plugin folders in `extensions/`, validates `manifest.json`, evaluates Chrome match patterns, stages enabled plugins into `profiles/active-extensions/`, and supports per-plugin enable/disable toggles.
- **Vane Shield:** Built-in ad and tracker blocker written in Rust that intercepts `fetch`, `XMLHttpRequest`, and `sendBeacon` requests for built-in tracker domains, common ad paths, and user-defined custom blocklists, reporting live counts back to the toolbar.
- **Popup-to-Tab Interception:** Captures `target="_blank"` and `window.open()` requests and opens them as Vane tabs instead of spawning separate OS windows.
- **Tab Memory Suspension:** Unloads idle background WebView2 instances (`ZZZ` badge) to reclaim RAM and restores them cleanly on click.
- **Split View:** Hosts two live WebView2 panes side by side inside one window with explicit pane focus headers.
- **Everyday Browser Tools:** `F12` DevTools, per-tab zoom (`Ctrl+=`, `Ctrl+-`, `Ctrl+0`), bookmarks, browsing history, `vane://newtab`, `vane://extensions`, `vane://history`, and `vane://settings`.
- **Atomic Session Persistence:** Saves tabs, bookmarks, history, Shield config, zoom levels, theme preference, and disabled plugins atomically with `.tmp`/`.bak` backup recovery and schema version guarding.

## Non-Goals

- Shipping or maintaining a secondary HTML/CSS layout engine.
- Embedding external browser chrome (double toolbars or duplicate tab strips).
- Supporting non-Windows platforms in v0.3.0.
