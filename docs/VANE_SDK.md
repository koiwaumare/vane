# VaneSDK (`v0.5.0`) — Browser Platform SDK & `vEngine` CEF 158 Core

`crates/vane-sdk` + `crates/vane-engine::cef_osr` + `crates/vane-worker` power the **`VaneOS → vEngine → VaneSDK → vModulo`** stack.

**`v1.6.46` (`VaneSDK v0.5.0`)** completes the public open-source readiness pass: renames internal spatial-audio, widget, sidebar, and CSS identifiers to Vane-native names (with backward-compatible state deserialization), removes third-party brand references across code and docs, and adds `LICENSE`, `SECURITY.md`, `CONTRIBUTING.md`, `THIRD_PARTY_NOTICES.md`, GitHub Actions CI & release workflows, and structured issue templates.

**`v1.6.45` (`VaneSDK v0.5.0`)** adds `ButtonMaterialStyle` (`LiquidGlass`, `WindowsFluent`, `OpaqueMatte`, `MaterialYou`) across `theme.rs`, `widgets.rs`, and `vane://` CSS (plus opt-in `wgpu-glass` feature flag), upgrades both Hover Address Bar (`38px`) and Universal Search (`42px`) into floating capsule pills with detached `6px`-gapped suggestion cards preserving real website favicons, unifies the Expanded Sidebar Media + Vane Acoustics dock (`50px`) and Hover Rail squircle with a mature 2-stage vAudio DSP chain (`24 Hz` HPF, glue compressor, `-1.0 dB` limiter, zero-squeak EQ), and ships **Vane Capture** (`vane://captures`, `Ctrl+Shift+S`, CDP PNG/JPEG/PDF + interactive region crop + gallery page).

**`v1.6.44` (`VaneSDK v0.5.0`)** ships **Obsidian-Graphite Hybrid Dark Mode** (`#0E1013` canvas, `#121418` chrome, `#1C1F24` elevated popups/cards, `#252930` matte controls, `1px` top specular rims, focused accent signals only), auto-adapts light custom sidebar/tab/handle colors into dark luminance via `adapt_color_for_dark_surface`, switches `set_theme` and `set_custom_part_color` to `theme::apply_with_style`, and aligns `vane://` Start Page, PDF Studio, and Notes dark palettes.

**`v1.6.43` (`VaneSDK v0.5.0`)** fixes vertical spacing and bottom clipping across all 5 popup menus by zeroing default `item_spacing.y` inside popup `CentralPanel` containers, giving micro-headers exact `16px` allocations, matching `6px` vertical and horizontal gaps in the `3×3` **Vane Acoustics** preset grid (`476px` tall), and sizing both `...` menus to `496px` (`464px` when PDF Studio is disabled).

**`v1.6.42` (`VaneSDK v0.5.0`)** unifies all 5 popup menus (**Hover `...`**, **Sidebar `...`**, **Extensions**, **Vane Acoustics**, **New Folder**) onto a single **Command Deck** design with vibrant solid squircles on every row, distinct icons for PDF Studio / Notes / Runtime Inspector / Developer Tools, 4-tile quick-action bars, micro-headers, monospace shortcut hints, icon-only Pin buttons in Extensions, interactive **`Presets | 10-Band EQ`** tabs (`3×3` grid + 10 live vertical EQ sliders) in Vane Acoustics, and pinned unclipped `TopBottomPanel` headers and footers.

**`v1.6.41` (`VaneSDK v0.5.0`)** fixes the System Settings right-pane blank area by moving the sticky header into a dedicated `64px` `TopBottomPanel::top("settings_pane_hdr")` after `SidePanel::left`, uses vibrant squircle icons only, applies hybrid section naming (`General`, `Appearance`, `Vane Vault`, `Vane Shield`, `Vane Acoustics`, `Vane Studio`, `Downloads`, `Performance`, `Extensions`, `System`, `About Vane`) with SDK pill badges in the header, and adds subtle Concept C ambient canvas tints behind frosted cards.

**`v1.6.40` (`VaneSDK v0.5.0`)** revamps the **System Settings** window into a **Frosted Glass** layout with search anchored inside the full-height sidebar, uppercase `CORE` / `SECURITY` / `WORKSPACE` / `SYSTEM` group headers, a live **Soft | Vibrant** squircle icon toggle (`settings_icon_style`), a sticky right-pane Section Title header, right-gutter scrollbar clearance, specular card edges, and a horizontal **Vane Browser** identity hero paired with stacked 2-line **Built-In Vane Suite** rows with icon badges and status pills.

**`v1.6.39` (`VaneSDK v0.5.0`)** redesigns Start Page **Media Insights** into **Magazine Glass Mosaic** (Concept B) with split `50/50` twin cinematic hero covers, full-bleed dark-scrim photography, frosted glass briefing panels, rotating big-picture positions (`Left`, `Center`, `Right`), expressive hover zoom (`scale(1.065)`), animated carousel progress bar, and rising `"Read story"` hover cues. Adds **zero-reload in-place DOM patching** (`build_media_insights_html`, `patch_newtab_news`, `set_newtab_news_loading`, `window.__vanePatchNews`) with subtle crossfade and spinning Refresh icon so switching categories, regions, display mode, or refreshing never reloads `vane://newtab`.

**`v1.6.38` (`VaneSDK v0.5.0`)** replaces the native OS `<select>` popup in the Start Page **Media Insights** region selector (`#vane-news-region`) with a custom rounded frosted-glass popover menu (`14px` radius, `32px` option rows, active checkmark, rotating chevron, `prefers-reduced-motion` guard, and keyboard `Escape`/`ArrowUp`/`ArrowDown` navigation).

**`v1.6.37` (`VaneSDK v0.5.0`)** converts the Start Page **Customize** button (`38×38`, `z-index: 45`), **Media Insights** **Refresh** button (`34×34`), and header **Off / Partial / Full** mode toggles (`30×28` segments) to crisp icon-only controls with tooltips, and compacts the **vShield** popover to `296×412` with balanced `12px` outer padding, `32px` uniform site-control rows, and an unclipped `32px` footer action.

**`v1.6.36` (`VaneSDK v0.5.0`)** adds a Google-inspired **At a Glance** header (live date, greeting, clock, and vShield chip) above a widened centered `760px` Start Page search pill, and restructures **Media Insights** into a 2-tier header (`34px` Region/Refresh/Mode controls + single horizontal topic strip), matched-height carousel + horizontal side cards (`316px`), unified glass/translucent surfaces, and footer clearance for `Customize`.

**`v1.6.35` (`VaneSDK v0.5.0`)** fixes **vShield** Pick Element / Zap Element cancellation by focusing the tab on start, adding a clickable **Cancel** button inside the floating banner, adding right-click (`contextmenu`) cancellation, moving `Escape` listening to `window` capture phase, and exposing `cancel_element_picker` / `window.__vanePickerCancel` wired to the native shell `Esc` handler (WebView2 and CEF).

**`v1.6.34` (`VaneSDK v0.5.0`)** recalibrates the **vShield** popover (`328×476`) with exact `item_spacing.y = 0.0` vertical rhythm, a compact 2-line hero status card with inline `Active`/`Paused` pill, neutral edge-aligned 3-column metrics, a labeled **Protection Level** pill selector, uniform `36px` site-control rows (identical icon/label/right-edge alignment + inset `1px` dividers), and an unclipped `36px` **Open vShield Dashboard** primary button.

**`v1.6.33` (`VaneSDK v0.5.0`)** updates `NavIcon::Reload` to a `324°` clockwise open circle ending at 12 o'clock with a right-pointing `>` chevron arrowhead.

**`v1.6.32` (`VaneSDK v0.5.0`)** upgrades `NavIcon::Reload` to a crisp circle with a solid clockwise triangle arrowhead and eliminates the Favorite / Bookmark pause-until-reload stall by loading WebView2 profile extensions once per context instead of on every tab, dropping stale views before raising reclaimed `SpareWebView`s synchronously (`wake_and_raise_webview` + `core.Stop()` on reused WebViews), and reconciling `visible_panes` after popovers before `sync_panes_smart()`.

**`v1.6.31` (`VaneSDK v0.5.0`)** adds emoji icon support to `BookmarkFolder` (curated + custom picker + `seguisym.ttf` fallback), redesigns the **vShield** popover (`324×418`) with reliable hover/sidebar toggling (`toggle_shield_popover` + foreground grace), aligns Settings sections with Vane SDK naming (`vCore`, `vElements`, `vVault`, `vShield`, `vAcoustics`, `Vane Studio`, `vTransfers`, `vPulse`, `vPlugins`, `VaneOS`, `Vane SDK`), restores the upright `NavIcon::Reload` arrowhead geometry, and speeds up tab and Favorite opening via batched init scripts, `InternalPageData::minimal()`, idle-pre-warmed hidden `SpareWebView` pools (`AtomicU64` tab-ID slots), normalized Favorite tab reuse, and background DNS pre-warming.

**`v1.6.30` (`VaneSDK v0.5.0`)** eliminates hover animation lag (`0ms` snap + tighter `vMotion` springs), fixes the `NavIcon::Reload` arc/arrowhead geometry, defaults startup to **New Tab** (with **Specific pages** + Windows Run key), adds Chrome-matched **Performance** & **System** panels (including Win32 battery Energy Saver polling and `--disable-gpu`), and adds the **`SecurityDefenseConfig`** runtime defense script (Transient User Activation, Abusive Experience Enforcement, First-Party Invisible Overlay Neutralizer, `rel="noopener noreferrer"`, Cross-Origin `iframe` sandbox guard, HTTPS-First, and time-ranged Delete Browsing Data).

**`v1.6.29` (`VaneSDK v0.5.0`)** removes the hover-rail active dot, remodels **Vane PDF Studio** and **Vane Notes** with Liquid Glass surfaces, adds Chrome-style **Zoom + Fullscreen** controls and a native **Bookmarks Popover** to both `...` menus, and wires `vane://settings` to `env!("CARGO_PKG_VERSION")`.

**`v1.6.28` (`VaneSDK v0.5.0`)** tightens sidebar tabs to compact vertical-tab scale (`tab_row_h: 24 / 28 / 32px`, `2px` pitch gap, `~30px` Balanced total pitch down from `~48–52px`, `8px` radius, `14px` favicons, `12px` labels, `18×18` close target, `34×16` RAM badge, `28px`/`24px` folder rows, `28px` `New Tab` / `Veil` row).

**`v1.6.27` (`VaneSDK v0.5.0`)** adds the **floating New Folder popover** (persisted folder color + quick-add open tabs) and rebuilds **Settings** on the calculated **`SettingsMetrics`** 4pt/8pt contract:
- Adds `BookmarkFolder.color: TabGroupColor` (serde-defaulted to `Blue`) and replaces the inline sidebar folder editor with `render_new_folder_popover_viewport()` (`320px` opaque rounded WGL popup, 6 color swatches, live tinted folder badge, open web tab multi-select, `Enter`/`Esc`/click-outside).
- Stops `apply_unified_scroll_style()` from mutating global `egui` widget fills/strokes, themes `vane_segmented` onto active `Palette`, adds `vane_field_input()` (`32px`, `8px` radius), and introduces `SettingsMetrics` across all 10 Settings sections with `toggle_row`, `row_divider`, calculated 2-column slider grids, and aligned About Suite / Keyboard Shortcut tables.

**`v1.6.26` (`VaneSDK v0.5.0`)** resolves **Vane Veil `0x8007139F` framing crashes**, boosts engine & tab-switch performance, adds the **Homepage Glass, Opacity & Blur Studio**, unifies scrollbars/menus/notifications, adds real **Download Pause / Resume / Cancel**, and adds a release-mode performance benchmark suite:
- Fixes **Vane Veil `HRESULT 0x8007139F`** via `should_enable_webview_extensions()` (never enabling extensions on private or internal WebViews) and wraps/clips `render_pane` error cards cleanly.
- Eliminates per-`open_tab` extension filesystem I/O, caches `RuntimeProcessStats` / `VEngineStatus` across `build_internal_data_for()`, switches `sync_panes_smart()` to a two-pass show-first / hide-second transition, and throttles thumbnail captures to `15s`.
- Adds **Homepage Glass, Opacity & Blur Studio** (animated split-line comparison canvas + 6 live sliders + presets), fixes `.nt-dropdown` readability floor (`>= 90%` opacity + blur), unifies floating `6px` rounded scrollbars across native egui & `vane://` pages, adds WebView2 `ICoreWebView2DownloadOperation` **Pause / Resume / Cancel**, upgrades top notice & Settings feedback banners, and aligns popup/menu metrics (Acoustics `412px`, dynamic Extensions height, Context Menu `296px`).

**`v1.6.25` (`VaneSDK v0.5.0`)** fixes **Vane Veil** Google/website loading, removes unnecessary spoofing, and eliminates false auto-recovery reloads & frame lag:
- Stops `VaneEngine::open_tab` from calling `clear_all_browsing_data()` mid-navigation on shared `context_private` (clearing only when the last Veil tab closes) and removes conflicting `--proxy-server`/`--lang` WebView2 browser-arg overrides.
- Removes `build_veil_spoof_js` and private-mode `Accept-Language`/Google rewrite spoofing across WebView2 and CEF OSR, removes the spoofing/region/proxy cards from the Veil homepage, and defaults **Vane Veil** search cleanly to **Google**.
- Tightens the **auto-recover watchdog** (foreground + 45s focus + prior-heartbeat + 90s stall + 180s cooldown, never looping on errored tabs), removes the 7s silent reload hijack and 30fps `EnumWindows`/DWM spam in the loading pill, throttles Win32 RAM polling to 10s (skipped during drags), and gates `MEDIA_BRIDGE_JS` FFT sampling to active playback.

**`v1.6.24` (`VaneSDK v0.5.0`)** fixes the sidebar/viewport seam and anchors the bottom dock flush:
- Merges the 6px sidebar resize strip directly into `vane_sidebar`, paints a unified `p.frame_bg` background layer, switches `VaneApp::clear_color` to `theme::palette_with_style`, harmonizes `WindowSurfaceStyle::Glass` light borders, and softens the single-pane viewport outline (`p.hairline * 0.55`).
- Removes the phantom `+36.0` bottom dock padding in `SidebarLayoutBudget::compute`, aligns bottom stack spacing to `GRID_2` (`8.0`) with zero trailing gap, and binds the active download pill to `ve_tokens.dl_pill_h` so the dock sits flush with the webpage viewport bottom edge.

**`v1.6.23` (`VaneSDK v0.5.0`)** completes the **full System-Wide Design Consistency Pass**:
- Normalizes **ALL native UI typography** in `main.rs` from **37 drifting sizes → strict 5-step `VTypeScale`** (`11.0 / 12.0 / 13.0 / 15.0 / 20.0`) and lifts **all 14 sub-`11px` CSS rules** in `internal_pages.rs` to `>= 11px`.
- Normalizes **all corner radii** across native UI and internal pages onto `VRadius` (`6 / 8 / 12 / 16 / 999`), snaps `add_space` & `Margin::same` onto the 4pt/8pt grid, and adds `paint_elevated_pill_with_stroke` to eliminate double-border stacking.
- Unifies **Settings** onto Vane's active `Palette` (removing hardcoded neutral greys and 4 uppercase eyebrow kickers), fixes the stale About badge (`Version 1.6.11` → `1.6.23`) and backend-truth copy, strips prose em dashes & decorative arrows, adds `@media (prefers-reduced-motion: reduce)` to **all internal pages** (PDF Studio & Notes included), and locks invariants into `internal_pages_meet_vane_design_invariants`.

**`v1.6.22` (`VaneSDK v0.5.0`)** executes the **Fallow + Codebase Health Cleanup Pass**:
- Configures **Fallow `4.0.1`** (`vane/.fallowrc.json`) so first-party JS/CSS passes with `0` dead code, `0` duplication, and `98.8` maintainability (ignoring vendored `extensions/ublock-origin-lite`).
- Extracts `crates/vane-app/src/popups.rs` (`make_popup_viewport_builder` & `make_resizable_popup_viewport_builder`) replacing **21 duplicated popup `ViewportBuilder` blocks** and structurally enforcing `.with_transparent(false)`.
- Replaces **29 raw `ui.button`/`ui.small_button` calls** with 8pt-grid single-line `widgets::vane_button` / `vane_primary_button` / `vane_chip_button` and wires `velements::GRID_4` for **0 Rust compiler warnings**.

**`v1.6.21` (`VaneSDK v0.5.0`)** fixes collapsed-rail tab/`+` overlap, removes sidebar divider lines, enforces a 4pt/8pt spatial grid & monotonic type scale (`VTypeScale`), adds `Motion: Smooth | None` (`reduce_motion`) with critically damped springs, upgrades hover preview readability & title stripping, and includes a full **Fallow + Rust/Clippy codebase health audit**.

**`v1.6.20` (`VaneSDK v0.5.0`)** upgrades sidebar & collapsed rail tab navigation:
- **Scrollable Collapsed Hover Rail:** Removes the 6-tab cap with smooth mouse-wheel scrolling across all open tabs, a micro scrollbar with an accent active-tab position tick, and a resting active-tab badge when collapsed.
- **Maintained Active Tab & Clear Pointer:** Both the collapsed rail and expanded sidebar now auto-scroll to center the active tab on switch, keep a pinned jump chip/banner (`▲` / `▼`) visible when scrolling away from the active tab, and render a bold left accent bar + right-pointing `▸` active tab pointer (plus focused-pane accent bars on split-screen pairs).

**`v1.6.19` (`VaneSDK v0.5.0`)** fixes **Auto-PiP** and **Vane Acoustics** on Stable WebView2:
- **User-Gesture CDP Execution (`eval_with_user_gesture`):** Uses `ICoreWebView2::CallDevToolsProtocolMethod("Runtime.evaluate", { userGesture: true })` so sidebar/tab-switch PiP requests (`requestPictureInPicture()`) and `AudioContext::resume()` always execute with real Blink transient user activation.
- **Offscreen PiP Keep-Alive & Auto-PiP on New Tab:** Keeps hidden WebViews active offscreen (`-32000, -32000`) during PiP entry grace and active PiP playback, enables `AutoPictureInPictureForVideoPlayback` + `mediaSession` `enterpictureinpicture` handler, and triggers Auto-PiP on both `switch_to_tab` and `open_new_tab_with_privacy`.
- **Full Vane Acoustics DSP Parity:** Persists and syncs all 11 sonic parameters across startup, `LoadFinished`, `MediaStateChanged`, and new tabs (`window.__vaneInitialSonic`), fixes M/S stereo width polarity inversion (`sideInv`), splits binaural ITD crossfeed into dual `cfLpL`/`cfLpR` lowpass filters, checks `hasCustomEq` in `isFlat`, guards cross-origin media elements (`canAttachMediaEl`), and aligns preset EQ curves with `AudioSpatialMode::preset_eq_bands()`.

**`v1.6.18` (`VaneSDK v0.5.0`)** sets **Stable WebView2** as the default runtime for full Chrome Web Store extensions, native hardware Picture-in-Picture, 4K DRM, and crisp ClearType DPI — while **preserving 100% of experimental `vEngine` CEF 158 OSR + `VaneSDK v0.5.0` intact** as an opt-in backend in Settings (**Tabs & Performance → Browser Engine Backend**). Both **`VaneShield` 3-layer YouTube ad-blocking** (`youtube_adblock_init_script_for_webview`) and **`Vane Veil` private-only region/proxy spoofing** run seamlessly on Stable WebView2 too.

**`v1.6.17` (`VaneSDK v0.5.0`)** redesigns **Vane Picture-in-Picture (PiP)** for pure video-only rendering:
- **DOM Ancestor Stacking-Context Isolation (`media_set_pip_layout`):** Walks from the active `<video>` up to `document.body`, tags ancestors with `data-vane-pip-ancestor="1"`, hides every other element cleanly with zero YouTube navbar/UI leakage, tracks SPA video switches via a 500ms interval, and dispatches `window.dispatchEvent(new Event('resize'))` on exit.
- **Minimalist Floating PiP & Main-Tab Placeholder:** Pure edge-to-edge video when idle; clean hover-only top scrim (title + circular **Back to Tab** & **Close** buttons with 8px gap), centered transport cluster (**Prev / Play-Pause / Next**), and slim bottom scrubber + **Mute** circle; main tab displays a calm **"Playing in Picture-in-Picture"** placeholder card with **"Return Video to Tab"** while keeping CEF sized at native PiP resolution.

**`v1.6.16` (`VaneSDK v0.5.0`)** fixes:
- **`libcef.dll` `0xc0000005` Crash Protection:** Guards `apply_proxy_to_context` with `can_set_preference("proxy")` + deferred UI-thread execution, posts `on_after_created` resize asynchronously, checks `closed` flags across CEF callbacks, wraps remaining callbacks in `catch_unwind`, and flushes queued UI tasks with a sync barrier before `cef::shutdown()`.
- **Full-Bleed Sharp OSR Canvas:** Orders `was_hidden(0)` **before** `notify_screen_info_changed()` / `was_resized()` / `invalidate()` when unhiding tabs, always fills `snapped_rect` with zero white strips, and uses `NEAREST` when 1:1 pixel-matched and `LINEAR` during resize.
- **Native CEF Media Controls & Floating Vane PiP:** Injects `VANE_MEDIA_OBSERVER_JS` (`__VANE_MEDIA__:` live metadata/time/mute sync), adds `media_toggle_play` / `media_toggle_mute` / `media_next` / `media_prev` / `media_seek` / `media_set_pip_layout` on `CefOsrManager`, and renders a floating AlwaysOnTop draggable/resizable **Vane Picture-in-Picture** viewport (with `auto_pip_on_switch`).

**`v1.6.15` (`VaneSDK v0.5.0`)** delivers:
- **Crisp 1:1 DPI-Native OSR Rendering:** Embeds `PerMonitorV2` DPI manifests into `Vane.exe` & `vEngineWorker.exe`, clamps DPR up to `4.0`, triggers immediate `notify_screen_info_changed()` / `was_resized()` / `invalidate()` on tab creation and frame-size mismatch, snaps OSR rects to exact physical pixels, switches textures to `TextureOptions::NEAREST`, and eliminates stretched frames via clipped native-size blitting.
- **3-Layer YouTube Ad Blocker (`VaneShieldEngine`):** Socket-level YouTube ad/beacon filtering (`doubleclick`, `2mdn`, `imasdk`, `/get_midroll_info`, `/api/stats/atr`, `/youtubei/v1/log_event`), cosmetic hiding of ad slots & anti-adblock modals, and document-start `youtube_adblock_js` (`ytInitialPlayerResponse` / `ytInitialData` traps, `JSON.parse` / `Response` / `XHR` pruning, automatic skip/mute/16x fast-forward & modal dismissal) with live `__VANE_SHIELD_YT__:` counters.
- **`Vane Veil` Quick Access:** Adds `ThePornDudes` (`https://theporndudes.com/`) exclusively on `Vane Veil` private tabs.

**`v1.6.14` (`VaneSDK v0.5.0`)** introduces:
- **Native Chrome Extensions in `vEngine` 158 OSR** (`--load-extension` + native `chrome-extension://` rendering inside OSR tabs with pending-restart notice on `vane://extensions`).
- **`Vane Veil` Ephemeral Private Mode** (obsidian dark-glass homepage redesign, private-only virtual location/timezone/geolocation/`Accept-Language` spoofing, Google NCR/global URL rewrite, private-only `SOCKS5`/`HTTP`/Tor proxy, and community uncensored search engines: `Startpage`, `SearXNG`, `Google Global NCR`, `Brave`, `DuckDuckGo`, `Custom`).
- **From-Scratch `VaneShieldEngine` (`crates/vane-sdk/src/shield.rs`)** — `O(labels)` reversed-domain trie, `Off / Basic / Moderate / Strict` modes, per-site overrides, EasyList-style custom rules, Element Picker cosmetic CSS hiding, strict-mode tracking-param stripping, upgraded Shield popover, and full **`vane://shield` Dashboard**.
- **Stability & Crash Guards** — FFI `catch_unwind` guards on CEF callbacks, explicit tab & `RequestContext` drop order before `cef::shutdown()`, audio frame bounds checking, and viewport/RGBA size guards before `ColorImage` / `set_partial`.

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
| **Smart DRM Auto-Routing** | `backend::is_drm_only_host` | Runs modern web apps natively on **`vEngine` CEF 158 OSR**, routing *only* Widevine-locked DRM streaming platforms to the on-demand Compatibility Host |
| **Pure-Rust `VaneSDK` Stack** | `crates/vane-sdk` | `net` (WinHTTP TLS 1.2/1.3, HTTP/2, Gzip/Deflate, DoH), `dom` (`vHTML5`), `css` (`vCSS`), `js` (`boa_engine`), `layout` (`taffy`), `media` (`image`/`zune-jpeg`/`resvg`), `hydrate`, `render`, `plugin` |

---

## Milestones

- **Milestone 1 (`v1.6.9`):** `VaneSDK v0.1.0` — pure-Rust `vNet`, `vHTML5`, `vCSS`, PNG/JPEG, forms & tables.
- **Milestone 2 (`v1.6.10`):** `VaneSDK v0.2.0` — `taffy` Flex/Grid, `resvg` SVG, WebP/GIF, SPA hydration.
- **Milestone 3 (`v1.6.11`):** `VaneSDK v0.3.0` — embedded **`boa_engine 0.20`** as `vJS` + interactive REPL drawer.
- **Milestone 4 (`v1.6.12`):** `VaneSDK v0.4.0` — **real `vEngine` CEF 158 Windowless OSR core**, branded **`vEngineWorker.exe`**, pre-socket **`vShield`**, direct PCM **`vAudio` DSP**, and smart DRM auto-routing.
- **Milestone 5 (`v1.6.14`):** `VaneSDK v0.5.0` — **`VaneShieldEngine`** (`O(labels)` trie + `vane://shield` dashboard + Element Picker), **native Chrome Extensions (`--load-extension`)**, and **`Vane Veil`** ephemeral private mode with virtual location, Veil-only proxy, and uncensored community search.

---

Made by **koiwaumare**.
