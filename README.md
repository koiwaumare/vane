# Vane

Lightweight Windows desktop web browser built in Rust on the **VaneOS → vEngine → vModulo** modular architecture.

## Highlights (v1.6.45)

- **Button & Surface Material Studio (`Settings -> Appearance`):** Added selectable `Liquid Glass` (curved dome sheen, specular lip, click-origin press wave), `Windows Fluent`, `Opaque Matte`, and `Material You` styles across all native controls and `vane://` internal pages, plus an optional `wgpu-glass` Cargo feature flag.
- **Ultra-Slim Capsule Search Bars:** Upgraded Hover Address Bar (`38px` pill) and Universal Search (`42px` pill) with detached `16px` rounded suggestion sheets separated by a `6px` channel while preserving real website favicons.
- **Compact Unified Media + Vane Acoustics Dock & Mature vAudio DSP:** Merged Expanded Sidebar media and Acoustics into one sleek `50px` glass pill, unified the Hover Rail button with animated EQ bars and live Now Playing inside the Acoustics popover, and upgraded vAudio DSP with a `24 Hz` subsonic HPF, 2-stage glue compressor + `-1.0 dB` true-peak safety limiter, and re-voiced zero-squeak EQ presets.
- **Vane Capture (`vane://captures`, `Ctrl+Shift+S`):** Added a Hover Rail capture button right above Media/Acoustics, `...` menu entries, floating `Visible / Region / Full Page` + `PNG / JPEG / PDF` capture toolbar, interactive region crop overlay, native WebView2 CDP screenshot/PDF capture, and the dedicated `vane://captures` gallery page.

## Highlights (v1.6.44)

- **Obsidian-Graphite Hybrid Dark Mode (Apple Pro + OLED):** Replaced muddy accent-tinted dark surfaces with a unified neutral matte hierarchy (`#0E1013` canvas, `#121418` sidebar, `#1C1F24` popups/cards, `#252930` interactive surfaces) with focused accent signals, subtle `1px` top specular rims, and synchronized `vane://` internal pages (Start Page, PDF Studio, Notes).
- **Auto-Adapt Light Custom Colors in Dark Mode:** Added hue-preserving luminance clamping (`adapt_color_for_dark_surface`) so saved light custom sidebar/tab colors (such as `#F9EFEA`) stay deep and high-contrast in Dark Mode with zero white-on-white breakage.

## Highlights (v1.6.43)

- **Popup Menu Spacing & Clipping Fix:** Eliminated double-spacing from default `egui` `item_spacing.y` across all 5 popup menus (`Hover ...`, `Sidebar ...`, `Extensions`, `Vane Acoustics`, and `New Folder`), normalized `16px` group headers with `8px` section gaps and `2px` row spacing, and recalibrated popup heights so `Developer Tools F12`, `Open Settings Tab Ctrl+,`, and the third Acoustics preset row (`Lounge | Night | Custom`) sit cleanly above pinned footers with zero clipping.

## Highlights (v1.6.42)

- **Unified 5-Menu Redesign (Sequoia Command Deck + All Vibrant Icons):** Rebuilt the Hover `...` Menu, Sidebar `...` Menu, Extensions popover, Vane Acoustics popover, and New Folder popover onto one cohesive design language with vibrant solid macOS squircles on every row, distinct icons (`Vane PDF Studio`, `Vane Notes`, `Runtime Inspector`, `Developer Tools`), 4-tile quick-action bars, uppercase micro-headers, right-aligned shortcuts (`Ctrl+H`, `Ctrl+J`, `Ctrl+,`, `F12`), and pinned unclipped footers.
- **Interactive `Presets | 10-Band EQ` Acoustics Popover:** Added a unified 4-column boost segmented bar, a tabbed switcher between a symmetric `3×3` preset grid (zero orphan pills) and 10 interactive vertical EQ sliders, plus a pinned `Auto-PiP / Reset / Open Studio` footer.
- **Extensions & New Folder Polish:** Replaced clunky `Pin`/`Unpin` text pills with clean `28×28` icon-only Pin buttons in Extensions, gave both Extensions and New Folder pinned headers and unclipped bottom action footers.

## Highlights (v1.6.41)

- **System Settings Layout Fix, Hybrid Naming & Vibrant Icons:** Fixed the blank right-pane bug by moving the sticky section header into a dedicated `64px` `TopBottomPanel::top` spanning only the right pane (so content cards never get pushed off-screen). Switched the sidebar to vibrant solid squircle icons only (removing the bottom toggle) and hybrid naming (`General`, `Appearance`, `Vane Vault`, `Vane Shield`, `Vane Acoustics`, `Vane Studio`, `Downloads`, `Performance`, `Extensions`, `System`, `About Vane`) with subtle SDK pills inside the sticky header and soft Concept C ambient canvas depth.

## Highlights (v1.6.40)

- **System Settings Revamp (macOS Sequoia + Frosted Glass Hybrid):** Moved the Settings search bar inside the top of a full-height frosted left sidebar, added uppercase group headers (`CORE`, `SECURITY`, `WORKSPACE`, `SYSTEM`) over Vane SDK module names, added a sticky right-pane Section Title header (`Open in Tab` + `Close` aligned right), gave scrollable cards proper right-gutter clearance so the scrollbar never touches borders, and added crisp top specular highlights on layered cards.
- **Switchable Sidebar Icon Style:** Added a persisted `settings_icon_style` preference with a compact **Icons: Soft | Vibrant** footer toggle in the Settings sidebar so you can flip between soft-tinted and vibrant solid squircle icons live.
- **Refined Vane SDK / About Tab:** Rebuilt the About card into a compact horizontal identity hero (`56×56` logo, version badge, tagline, right-aligned GitHub/Inspector/DevTools buttons) above stacked 2-line **Built-In Vane Suite** rows with soft vector icon badges and right-aligned status pills.

## Highlights (v1.6.39)

- **Magazine Glass Mosaic News Feed (Concept B):** Rebuilt Start Page **Media Insights** with split `50/50` twin cinematic hero covers (left interactive carousel with animated `7s` progress bar + right full-bleed cover), full-bleed dark-scrim photography on almost every card, frosted glass **Quick Briefing** / **Top Reads** / **More Stories** digest panels, rotating section layouts (`Left`, `Center`, `Right`), expressive `scale(1.065)` photo zoom, card lift, diagonal arrow glide, and rising `"Read story"` hover reveal.
- **Zero-Reload In-Place News Updates:** Switching news categories, region, display mode, or clicking Refresh now updates only `#vane-media-insights-host` via `window.__vanePatchNews(...)` with a subtle crossfade and spinning Refresh icon instead of reloading `vane://newtab` or jumping scroll.

## Highlights (v1.6.38)

- **Custom Rounded Region Dropdown:** Replaced the native square OS `<select>` menu on the Start Page **Media Insights** region selector with a custom frosted-glass Vane popover (`14px` radius, `32px` rounded options, active checkmark, animated rotating chevron, outside-click/Escape dismissal, and Up/Down arrow keyboard navigation) matching the pill controls beside it.

## Highlights (v1.6.37)

- **Homepage Icon-Only Controls:** Converted the floating **Customize** button into a `38px` circle icon button with `z-index: 45` so it never ducks behind news cards, converted **Refresh** into a `34px` circle icon button, and replaced the **Media Insights** `Off / Partial / Full` text segment with icon-only toggles (with accessible tooltips).
- **Compact vShield Popover:** Tightened the **vShield** popover from `328×476` to `296×412` while keeping the exact vertical rhythm, aligned `32px` site-control rows, inset dividers, and unclipped **Open vShield Dashboard** button.

## Highlights (v1.6.36)

- **Homepage At a Glance & Wide Centered Search:** Added a Google-inspired **At a Glance** header above the search bar (live date, greeting, local clock, and clickable vShield blocked-count chip with frosted contrast over wallpapers) and widened/centered the search pill (`760px`) flush with its suggestions dropdown.
- **Unified Media Insights News Menu:** Rebuilt Media Insights into a crisp 2-tier layout (title + story count + uniform `34px` Region / Refresh / Mode controls on row 1; single horizontal icon-pill category strip on row 2), matched carousel and horizontal side-card heights (`316px`), added 3-line headline clamping, unified glass/translucent card surfaces, and added bottom footer clearance for the Customize button.

## Highlights (v1.6.35)

- **Reliable Pick & Zap Element Cancel:** Added a clickable **Cancel** button inside the floating picker/zapper banner, right-click cancellation, `window`-level capture `Escape` handling, immediate WebView focus on launch, and native shell `Esc` forwarding (`cancel_element_picker` / `window.__vanePickerCancel`) across both WebView2 and CEF tabs.

## Highlights (v1.6.34)

- **Calibrated vShield Popover Hierarchy & Spacing:** Sized the floating **vShield** popover to `328×476` with zero hidden `egui` vertical double-spacing, a compact 2-line hero card with an inline `Active`/`Paused` pill, clean neutral 3-column metrics aligned flush edge-to-edge, a labeled **Protection Level** section, uniform `36px` site-control rows with identical icon/label/right-edge alignment and inset hairline dividers, and a fully visible `36px` **Open vShield Dashboard** footer button.

## Highlights (v1.6.33)

- **12 O'Clock Chevron Reload Icon:** Redrew `NavIcon::Reload` as a crisp `324°` clockwise open circle ending at 12 o'clock with a clean right-pointing `>` chevron arrowhead matching the requested sketch.

## Highlights (v1.6.32)

- **Circle-with-Arrow Reload Icon:** Updated `NavIcon::Reload` to a nearly-closed `299°` clockwise circle paired with a crisp solid triangle arrowhead.
- **Instant Favorite & Bookmark Opening (No Manual Reload):** Stopped redundant per-tab `AddBrowserExtension` registration on the shared WebView2 profile, woke reclaimed `SpareWebView` / reused WebViews synchronously on top (`wake_and_raise_webview` + `core.Stop()` for stale pending navigations), and reconciled `visible_panes` after popovers so newly opened or switched bookmark tabs display immediately without pausing or requiring manual reload.

## Highlights (v1.6.31)

- **Emoji Icons for Folders:** Added persisted `BookmarkFolder.icon` emoji support, Windows `seguisym.ttf` symbol/emoji fallback, and a curated 16-tile emoji + custom emoji picker inside the **New Folder** popover, rendered across both the sidebar and Bookmarks popover.
- **Redesigned vShield Popover & Reliable Toggle:** Rebuilt the **vShield** floating dashboard (`324×418`) with a hero status card and power toggle, 3-column metric cards, a 4-segment mode pill (`Off / Light / Moderate / Strict`), site controls card, and full-width dashboard button; added `toggle_shield_popover()` with hover-transition foreground grace so clicking the shield works reliably in both expanded sidebar and hover address bar modes.
- **Vane SDK Settings Naming:** Aligned all 11 Settings sections across both the native Settings window and `vane://settings` with Vane SDK names (`vCore`, `vElements`, `vVault`, `vShield`, `vAcoustics`, `Vane Studio`, `vTransfers`, `vPulse`, `vPlugins`, `VaneOS`, `Vane SDK`) while preserving all plain-English search keywords.
- **Faster Tab & Favorite Opening:** Batched main-frame init scripts into a single COM call, avoided cloning full `InternalPageData` on external navigations via `InternalPageData::minimal()`, added idle-pre-warmed hidden `SpareWebView` pools (web + internal) with `AtomicU64` tab-ID slots, matched open favorites by normalized URL, and added one-time background DNS pre-warming for pinned favorites.
- **Adjusted Reload Icon:** Restored the upright top-right arrowhead stance on `NavIcon::Reload` with crisp, non-overlapping clockwise barbs.

## Highlights (v1.6.30)

- **Instant 0 ms Hover & Crisp Motion:** Snapped `hover_t` / `snappy_hover_t` to instant response and tightened `vMotion` spring presets (`1600/80`, `1225/70`, `1024/64`, `784/56`) for zero hover lag or fade trails.
- **Fixed Reload Button Icon:** Rebuilt `NavIcon::Reload` with a clean `281°` clockwise open arc and non-overlapping arrowhead barbs.
- **On Startup, Performance & System (Chrome-Matched):** Defaulted startup to **New Tab** with **Continue where you left off**, **Specific pages** URL editor, and **Launch Vane when Windows starts**; added **Performance** (Alerts, dotted inactive tab rings, hover preview RAM, Always Active Sites, Memory Saver, Win32 Energy Saver battery polling, Preload) and **System** (Background apps, Hardware Acceleration `--disable-gpu` toggle, System notifications, Windows proxy shortcut, 2-step Reset Settings).
- **Hardened Anti-Popup & Clickjacking Security Defense:** Added real runtime `SecurityDefenseConfig` JS engine enforcing **Transient User Activation** (single-use gesture token), **Abusive Experience Enforcement**, **First-Party Invisible Overlay Neutralizer**, default **`rel="noopener noreferrer"`**, **Cross-Origin `iframe` redirect guard**, **HTTPS-First** upgrades, **Site Permissions**, **Cookie exceptions**, and time-ranged **Delete Browsing Data** (`15m / 1h / 24h / 7d / All`).

## Highlights (v1.6.29)

- **Cleaner Hover Mode Tabs:** Removed the bottom accent dot inside active hover-rail tabs and centered their favicons cleanly inside the accent-bordered pill.
- **Liquid Glass Vane PDF Studio & Vane Notes:** Remodeled both `vane://pdf` and `vane://notes` with atmospheric ambient backdrops, floating rounded `backdrop-filter: blur(...) saturate(...)` glass rails/toolbars, specular top-rim highlights, layered soft shadows, and unified `6px` rounded scrollbars while keeping full contrast and reduced-motion support.
- **Chrome-Style Zoom & Bookmarks in Menus:** Added a Chrome-inspired Zoom card (`-` / `100%` / `+` + Fullscreen) and a **Bookmarks** row opening a new native rounded **Bookmarks Popover** (`368×448`) with live search, bookmark-tab toggle, favorites + colored folders, and quick `New Folder` launch in both the expanded sidebar and hover rail `...` menus.
- **Dynamic `vane://settings` Version:** Replaced the stale hardcoded `Vane 1.6.7` string with `env!("CARGO_PKG_VERSION")`.

## Highlights (v1.6.28)

- **Compact Chrome/Arc Vertical Tabs:** Reduced sidebar tab height (`24 / 28 / 32px` for Compact / Balanced / Spacious, down from `32 / 36 / 40px`), tightened vertical rhythm to a single `2px` gap (removing stacked `egui` + `add_space(4.0)` `~12px` spacing), and proportionally scaled corner radii (`8px`), favicons (`14px`), title text (`12px`), close button (`18×18`), RAM badges (`34×16`), folder rows (`28px` / `24px`), and the `New Tab` / `Veil` row (`28px`).

## Highlights (v1.6.27)

- **Arc-Style New Folder Popup:** Replaces the inline sidebar folder input with a native rounded floating **New Folder** popover featuring live folder color tinting (6 persisted `TabGroupColor` swatches), focus-ready name field, optional quick-add of open web tabs, and `Enter` / `Esc` / click-outside dismissal.
- **Calculated Settings System Overhaul:** Fixes `apply_unified_scroll_style()` widget border/fill corruption, unifies `apple_segmented` and `apple_field_input` onto Vane's active `Palette`, introduces `SettingsMetrics` (`920×640`, `56px` header, `224px` rail, `24×20` padding, `16px` card padding, `12px` card/body gaps, `32px` controls, `36px` rows), and replaces all remaining raw checkboxes, sliders, `ui.button`, `selectable_label`, and `TextEdit` controls across all 10 Settings sections with calibrated `toggle_row`, `row_divider`, `apple_field_input`, `apple_slider`, and aligned 2-column grids.

## Highlights (v1.6.26)

- **Vane Veil Fix (`0x8007139F`):** Isolated private Veil tabs from WebView2 extension flags via `should_enable_webview_extensions()` and framed/clipped `render_pane` error cards cleanly.
- **Smoother Tab Switching & Engine Performance:** Two-pass show-first/hide-second `sync_panes_smart()`, cached extension counts (zero per-`open_tab` disk I/O), cached process/engine stats, and throttled `15s` thumbnail captures.
- **Homepage Glass, Opacity & Blur Studio:** Live animated split-line preview in **Settings → Appearance** with independent opacity & blur sliders for Search/Dropdown, Cards/Privacy, and Media Insights, plus readable `.nt-dropdown` backing (`>= 90%` opacity).
- **Download Pause / Resume / Cancel & Polished Notifications:** Real WebView2 `ICoreWebView2DownloadOperation` controls in Download Toast & Downloads popover, iOS/macOS-style top notification card with timeout bar, floating Settings banner (no missing `✓` glyph), unified floating `6px` scrollbars across native & web UI, and tightened Acoustics/Extensions/Context Menu/More spacing.

## Highlights (v1.6.25)

- **Clean Vane Veil & Google Search:** Removed unnecessary region, timezone, geolocation, and proxy spoofing from **Vane Veil** (both UI and runtime), fixed private WebView2 mid-navigation browsing-data wipes so Google and all websites load reliably, and defaulted Veil search to **Google**.
- **Zero False Auto-Recovery & Smoother Frames:** Fixed the watchdog so switching back to healthy tabs never triggers false reloads or freezes, removed the 7s silent reload hijack and 30fps `EnumWindows` spam on the loading pill, throttled Win32 RAM snapshots during idle/drags, and gated audio FFT polling to active media playback.

## Highlights (v1.6.24)

- **Seamless Sidebar/Viewport Seam:** Merges the 6px right-edge resize strip into `arc_sidebar`, aligns `VaneApp::clear_color` with `theme::palette_with_style`, paints a full-screen `p.frame_bg` backdrop, harmonizes `WindowSurfaceStyle::Glass` light borders, and softens the single-pane viewport outline.
- **Flush Bottom Sidebar Container:** Eliminates the unused `+36px` dock gap in `SidebarLayoutBudget::compute`, snaps bottom stack gaps to `8pt` (`GRID_2`), and wires the active download pill to `ve_tokens.dl_pill_h` so the bottom dock aligns flush with the bottom edge of the webpage viewport.

## Highlights (v1.6.23)

- **System-Wide `MengTo/Skills` Design Consistency Pass:** Collapsed **37 drifting font sizes → 5 strict `VTypeScale` tokens** (`11 / 12 / 13 / 15 / 20px`), unified corner radii onto `VRadius` (`6 / 8 / 12 / 999px`), snapped spacing/margins to the 4pt/8pt grid, and eliminated double-border pill stacking via `paint_elevated_pill_with_stroke`.
- **Unified Settings & Product Truth:** Removed hardcoded Settings greys and 4 eyebrow kickers so Settings inherits Vane's active accent theme seamlessly; fixed the stale About badge (`1.6.11` → `1.6.23`) and dynamic backend copy; stripped prose em dashes & decorative arrows.
- **100% Internal Page Standards:** Lifted all sub-`11px` CSS rules to `>= 11px`, added `@media (prefers-reduced-motion: reduce)` to **Vane PDF Studio** and **Vane Notes**, and locked invariants into automated tests.

## Highlights (v1.6.22)

- **Fallow `4.0.1` Configured & Clean:** Added `.fallowrc.json` scoping Fallow to first-party extension code (`0` findings, `98.8` maintainability score).
- **Shared Popup Viewport Builder (`popups.rs`):** Replaced 21 duplicated `ViewportBuilder::default()` blocks with `make_popup_viewport_builder` / `make_resizable_popup_viewport_builder`, structurally guaranteeing opaque borderless popups on Windows WGL.
- **Unified Buttons & Zero Compiler Warnings:** Replaced 29 raw `ui.button`/`ui.small_button` calls with single-line 8pt-grid `widgets.rs` buttons and wired `velements::GRID_4` (**0 Rust compiler warnings**).

## Highlights (v1.6.21)

- **Zero-Overlap Collapsed Rail:** Fixes the `+` New Tab button overlapping Tab 1 by switching the scrollable rail list to `ui.new_child(...)` and hugging actual tab count when fewer tabs fit without scrolling.
- **Clean Lineless Sidebar & 8pt Spatial Grid:** Removes all horizontal separator lines and edge bars from both sidebar and rail, snaps row heights, radii, and button padding to a 4pt/8pt grid (`VTypeScale`: `11/12/13/15/20px`), strips `(110) ` unread prefixes, and uses calm dot/ring active indicators.
- **Critically Damped Motion + Reduced Motion Setting:** Eliminates spring bounce (`ζ >= 1.0`) and adds **Settings → Appearance → Motion (`Smooth | None`)**.
- **Upgraded Hover Preview:** Always shows favicon, strips unread title badges, prevents title/badge collision, and upgrades readability on a `280×216` 8pt-grid card.

## Highlights (v1.6.20)

- **Scrollable Collapsed Rail Tabs:** Removes the 6-tab limit in the collapsed hover rail with smooth scrolling across all open tabs, a micro scrollbar with an accent position tick for the active tab, and a pinned active-tab badge even when the hover drawer is closed.
- **Maintained Active Tab & Clear Pointer:** Auto-scrolls to the active tab on switch in both the rail and expanded sidebar, displays a sticky clickable **Current** jump chip/banner (`▲`/`▼`) whenever you scroll away from the active tab, and highlights the active tab with a bold left accent bar + right-pointing `▸` pointer (plus per-pane bars on split pairs).

## Highlights (v1.6.19)

- **Working Auto-PiP & Manual PiP on Stable WebView2:** Invokes `requestPictureInPicture()` with real Blink user activation (`ICoreWebView2::CallDevToolsProtocolMethod("Runtime.evaluate", { userGesture: true })`), enables `AutoPictureInPictureForVideoPlayback` + `mediaSession` handler, triggers Auto-PiP on both tab switching and opening new tabs, and keeps PiP source WebViews active offscreen (`-32000, -32000`) so PiP never aborts or freezes.
- **Fixed Vane Acoustics Studio DSP:** Syncs all 11 sonic parameters across startup, `LoadFinished`, `MediaStateChanged`, and new tabs (`window.__vaneInitialSonic`), wakes `AudioContext` via user gesture, fixes M/S stereo width polarity inversion (`sideInv`), splits binaural ITD crossfeed into dual `cfLpL`/`cfLpR` lowpass filters, honors custom 10-band EQ in `isFlat`, guards cross-origin media elements (`canAttachMediaEl`), and aligns WebView2 preset EQ curves with `AudioSpatialMode::preset_eq_bands()`.

## Highlights (v1.6.18)

- **Stable WebView2 Default + Opt-In Experimental `vEngine` (CEF 158 + `VaneSDK v0.5.0`):** Defaults to **Stable (WebView2)** for full Chrome Web Store extensions, native hardware Picture-in-Picture, 4K DRM, and rock-solid performance — while keeping the entire `vEngine` CEF 158 OSR + `VaneSDK v0.5.0` stack compiled, preserved, and selectable anytime in **Settings → Tabs & Performance → Browser Engine Backend**.
- **WebView2 `VaneShield` YouTube Adblock & `Vane Veil`:** Brings `VaneShieldEngine`'s 3-layer YouTube ad-blocking (`youtube_adblock_init_script_for_webview` + categorized `vane://shield` counters) and `Vane Veil` private-only region/proxy spoofing directly into WebView2 tabs.
- **Clean Extension Management:** Suppresses CEF restart-required banners when running on Stable WebView2 (extensions reload live).

## Highlights (v1.6.17)

- **True Video-Only Vane Picture-in-Picture (PiP):** Uses full DOM ancestor stacking-context isolation (`data-vane-pip-ancestor="1"` + `data-vane-pip-video="1"`) to hide every YouTube navbar, Subscribe button, and page overlay with zero leakage, automatically tracks SPA video switches, and cleanly restores the desktop layout on exit.
- **Minimalist Apple/Arc Floating Player & Main-Tab Placeholder:** Shows 100% pure edge-to-edge video when idle, non-overlapping translucent hover controls (top circular **Back to Tab** & **Close**, centered **Prev / Play-Pause / Next**, slim bottom scrubber + **Mute**), sharp 1:1 DPI-matched PiP sizing, and a calm **"Playing in Picture-in-Picture"** placeholder card in the source tab.

## Highlights (v1.6.16)

- **`libcef.dll` Crash Fix & Clean Shutdown:** Fixes `0xc0000005` access violations by guarding `apply_proxy_to_context` with `can_set_preference("proxy")` + deferred execution, making `on_after_created` resize async, guarding callbacks against `closed` tabs, wrapping remaining CEF handlers in `catch_unwind`, and running a UI-thread barrier flush before `cef::shutdown()`.
- **Full-Bleed Crisp OSR Canvas:** Fixes the right/bottom white strip when unhiding tabs (`was_hidden(0)` before `notify_screen_info_changed()`/`was_resized()`/`invalidate()`), always renders full-bleed across `snapped_rect`, and switches dynamically between `NEAREST` (1:1 crisp) and `LINEAR` (smooth during resize).
- **Working Media Controls & Floating Vane PiP:** Adds `VANE_MEDIA_OBSERVER_JS` live telemetry, native CEF play/pause/mute/prev/next/seek transport controls across the sidebar card, collapsed rail, and tab menu, plus a floating AlwaysOnTop **Vane Picture-in-Picture** viewport supporting `auto_pip_on_switch`.

## Highlights (v1.6.15)

- **Crisp 1:1 DPI-Native `vEngine` OSR:** Embedded Windows `PerMonitorV2` DPI manifests in both `Vane.exe` and `vEngineWorker.exe`, immediate DPR/resize resync on tab creation and mismatch, physical-pixel rect snapping, `TextureOptions::NEAREST`, and clipped native-size blitting eliminate bilinear softening and stretch blur.
- **3-Layer YouTube Ad Blocker (`VaneShieldEngine`):** Blocks YouTube ad/beacon endpoints at the socket layer (preserving BotGuard and playback streams), injects YouTube cosmetic rules at document start, and runs idempotent `youtube_adblock_js` (pruning `adPlacements` / `playerAds` / `adSlots` from SSR globals, `JSON.parse`, `Response`, and `XHR`, auto-skipping/fast-forwarding any residual ads, dismissing enforcement modals, and reporting live Shield counts).
- **`Vane Veil` Quick Access:** Includes `ThePornDudes` (`https://theporndudes.com/`) exclusively on Vane Veil private tabs (never shown on normal New Tab pages).

## Highlights (v1.6.14)

- **Native Chrome Extensions (`vEngine` 158 OSR):** Loads enabled unpacked MV2/MV3 extensions natively via `--load-extension`, renders `chrome-extension://` pages inside OSR tabs, and shows a pending-restart banner on `vane://extensions` when extensions change.
- **`Vane Veil` Ephemeral Private Mode:** Rebrands Private Browsing to **`Vane Veil`** with an obsidian dark-glass homepage, **Veil-only** virtual region/timezone/geolocation/`Accept-Language` spoofing, localized Google→NCR rewriting, Veil-only `SOCKS5`/`HTTP`/Tor proxy support, and uncensored community search engines (`Startpage`, `SearXNG`, `Google Global NCR`, `Brave`, `DuckDuckGo`, `Custom`).
- **From-Scratch `VaneShieldEngine` (`VaneSDK v0.5.0`):** Pure-Rust `O(labels)` reversed-domain trie blocker with `Off / Basic / Moderate / Strict` modes, per-site overrides, custom EasyList-style rules, strict tracking-parameter stripping, interactive **Pick Element** cosmetic hiding, upgraded Shield toolbar popover, and dedicated **`vane://shield` Dashboard**.
- **Crash Hardening:** Adds `catch_unwind` guards around CEF FFI callbacks, explicit tab & `RequestContext` drop ordering before `cef::shutdown()`, audio frame bounds checks, and viewport/RGBA size guards prior to GPU texture uploads.

## Highlights (v1.6.13)

- **D3D11 GPU-Accelerated `vEngine` OSR (`VaneSDK v0.4.1`):** Enables `--use-angle=d3d11`, `--enable-zero-copy`, `--enable-accelerated-video-decode`, `--enable-accelerated-mjpeg-decode`, `--disable-gpu-vsync`, and `CanvasOopRasterization` / `PlatformHEVCDecoderSupport` / `DirectCompositionVideoOverlays` with automatic primary-monitor refresh-rate matching (`60–144 Hz`).
- **Dirty-Rect Partial Texture Upload & Word-Aligned Swizzle:** `copy_bgra_subrect_to_rgba` + `u32` BGRA→RGBA swizzle + caller-reused scratch buffer + `egui::TextureHandle::set_partial` eliminate per-frame 8 MB allocations during video playback and animations.
- **Silky Smooth Scroll Physics & Native Clipboard:** Per-tab `CefInputState` deduplicates redundant mouse moves, drives exponential kinetic scrolling (`MouseWheelUnit::Line` / `Page`) and sub-pixel 1:1 trackpad glides (`Point`), wires native CEF `copy`/`cut`/`paste`/`select_all`/`undo`/`redo`, and supports edge-to-edge HTML5 fullscreen (`on_fullscreen_mode_change`).
- **Vane AI Disabled by Default:** `enable_vane_ai` defaults to `false`, and all AI hover zones, shortcuts (`Ctrl+Shift+A`), side panels, floating Dynamic Island, and context menu entries stay completely hidden when disabled.

## Highlights (v1.6.12)

- **Real `vEngine` CEF 158 Windowless OSR Core (`VaneSDK v0.4.0`):** Embeds open-source **Chromium 158 (`cef` 158.0.7)** directly inside Vane's `egui` canvas (`vElements`) — full Blink + V8 + Skia + WebGL/WebGPU + VP9/AV1/Opus HTML5 video + native Chrome DevTools on every site (YouTube, Gmail, Figma, Discord, etc.) with **zero synthetic UI forms**, zero black resize glitches, and zero `msedgewebview2.exe` processes.
- **Branded `vEngineWorker.exe` Subprocess:** Dedicated renderer/GPU/utility worker executable (`crates/vane-worker`) carrying Vane's Concept B Compass Cut logo and PE version info.
- **Pre-Socket `vShield` (Manifest V3 Immune):** Intercepts ad/tracker requests in Rust at `ResourceRequestHandler::on_before_resource_load` **before Chromium opens a socket**, feeding live Privacy Report counts.
- **Direct PCM `vAudio` DSP (`VaneAudioDspOutput`):** Hooks `AudioHandler::on_audio_stream_packet` into a real-time 10-band RBJ biquad EQ, sub/tweeter shelves, preamp boost, mid/side stereo width, 380 µs binaural ITD crossfeed, tanh soft limiter, and zero-latency 32-band FFT visualizer (automatically passes through when Flat).
- **Smart DRM Auto-Routing:** Runs all standard & streaming sites (including YouTube) on **`vEngine` CEF 158 OSR**; only Widevine-locked hosts (Netflix/Spotify/Disney+/Prime Video/Max/Hulu/Apple TV+) route on-demand to the Compatibility Host. See [docs/VANE_SDK.md](docs/VANE_SDK.md).

## Highlights (v1.6.11)

- **VaneSDK `v0.3.0` (Milestone 3 — `vJS` Runtime):** Embeds **`boa_engine 0.20`** (100% pure-Rust ECMAScript engine) as `vJS` inside `crates/vane-sdk/src/js.rs`, wired to real DOM/Web APIs (`document`, `window`, `console`, `location`, `navigator`, `localStorage`, `sessionStorage`, `setTimeout`, `queueMicrotask`) with strict loop/recursion limits, automatic inline `<script>` execution before paint, and a live docked **`vJS Console` REPL** right inside `vRenderM Native`.
- **Screenshot Polish:** Extracts real channel names, view counts & duration badges from YouTube's `lockupViewModel` cards, and adds generous bottom dock clearance in `vElements` (`SidebarLayoutBudget`).

## Highlights (v1.6.10)

- **VaneSDK `v0.2.0` (Milestone 2):** Adds real **`taffy`** CSS Flexbox/Grid layout (`layout.rs`), **`resvg`** SVG vector rasterization + **WebP/GIF** image decoding (`media.rs`), and pure-Rust **SPA Hydration** (`hydrate.rs`) for **YouTube** (`ytInitialPlayerResponse` + `ytInitialData` watch hero, search bar & related video grid), **Next.js** (`__NEXT_DATA__`), and **OpenGraph / JSON-LD** — rendering JS-heavy pages natively with **zero WebView2 host**. See [docs/VANE_SDK.md](docs/VANE_SDK.md).

## Highlights (v1.6.9)

- **VaneSDK `v0.1.0` (`crates/vane-sdk`):** Vane's own pure-Rust browser SDK (`VaneOS → vEngine → VaneSDK → vModulo`) providing `net` (TLS 1.2/1.3, HTTP/2, desktop UA, Gzip/Deflate + `flate2` fallback, post-redirect URL tracking, RFC 6265 cookie jar, 24 MB LRU cache, Cloudflare DoH diagnostics), `dom` (`vHTML5` arena tree + implicit auto-closing + entity decoding), `css` (`vCSS` cascade + `display: none` pruning + contrast guard), `media` (PNG + pure-Rust JPEG decoder), `render` (concurrent `vRenderM` pipeline with `NavBar`, inline links, images, tables & GET/POST forms), and `plugin` (`VaneModule` trait). See [docs/VANE_SDK.md](docs/VANE_SDK.md).
- **Rich `vRenderM Native` UI:** Displays real decoded PNG/JPEG images, horizontal navigation bars, styled inline links, bordered tables, and working interactive HTML forms with **zero WebView2 host** spawned.

## Highlights (v1.6.8)

- **VaneOS → vEngine → vModulo Architecture:** Clean 3-tier hierarchy coordinating 10 modular subsystems — `vRenderM`, `vElements`, `vMedia`, `vAudio`, `vMotion`, `vNet`, `vShield`, `vVault`, `vExtensions`, and `vWorkspace` — observable live on `vane://inspector`.
- **Phase-1 Pure-Rust `vRenderM` Native Backend:** New pluggable migration engine (`Hybrid Migration`, `Native First`, or `Standalone vRenderM`) powered by native WinHTTP HTTPS fetching plus Vane's from-scratch `vHTML5` / `vCSS` / `vLayout` pipeline rendered directly on Vane's GPU canvas with **zero bridge host** spawned for native tabs. Switch any tab with 1 click from the tab context menu.
- **`vElements` Persistent & Adaptive UI Engine:** Responsive breakpoints (`Auto` / `Compact` / `Balanced` / `Spacious`, persisted across restarts) and collision-proof `SidebarLayoutBudget` math permanently eliminate bottom sidebar dock clipping across every viewport height, media card, Acoustics bar, and download state.
- **Fixed Settings → Tabs & Performance:** Live fading confirmation pill + instant cross-viewport repaint on every change, active `auto_recover_tabs` 5s watchdog, waking `auto_refresh_secs` countdown (for both native and compatibility tabs), `Smart Tab Memory`-aware idle auto-sleep, immediate rule-based auto-grouping, and `pdf_studio_enabled` enforcement across More menus and `vane://pdf`.
- **Built-in Vane Suite:** Vane Acoustics (6-channel HRTF, 10-band EQ, 32-band FFT), Vane Notes (Apple Notes-style studio), Vane PDF Studio, Vane Vault (DPAPI + TOTP 2FA + Wallet), Vane Command (`Ctrl+Space`), uBlock Origin Lite + built-in Vane Shield, and `vMotion` kinetic spring physics.

Made by **koiwaumare**.

## Features (v0.9.0)

- **Vane Aerofoil Monogram & Native Windows Identity:** Startup-grade folded-ribbon geometric `V` logo embedded as a multi-resolution `.ico` (`16`–`256px`) with PE `VERSIONINFO`, `AppUserModelID` (`Vane.Browser.Desktop`), and `WM_SETICON` so Windows Task Manager, Sound Mixer, Taskbar, and Alt-Tab identify Vane natively.
- **Live Runtime & Library Inspector (`vane://inspector` / `Ctrl+Shift+I`):** Real-time Windows Working Set memory telemetry for the Rust shell and all descendant Chromium processes, architecture differentiators, and a verified audit of every running crate and loaded MV3 extension.
- **Arc Accent Frame Themes:** 5 unified solid tinted frames (`Cloud`, `Blossom`, `Sage`, `Lavender`, `Paper`) in Light and Dark mode with hue-tinted ink contrast.
- **Redesigned Sidebar & Tab Groups:** Capsule address bar (`17px` radius), logo-only pinned favorites, collapsible bookmark folders, color-coded **Tab Groups** (create inline, click dot to cycle color, drag tabs into groups, collapse/expand, group actions in tab menu), **Downloads** dock button with live indicator, and top 3-dot window drag strip.
- **Collapsed `40px` Rail:** Responsive Min / Max / Close controls, instant synchronous drag on the middle 3-dot grip pill (double-click to maximize/restore), compact media/PiP control, and lower `...` transparent rounded popup.
- **Media Pipe & Picture-in-Picture:** Expanded bottom media card with Prev / Play-Pause / Next / **PiP** (`Alt+P`) / Mute controls and a slim interactive progress seek bar.
- **Unified Transparent Floating Pills & Popovers:** Per-pixel transparent viewports with `DWMNCRP_DISABLED` and 2-layer downward offset drop shadows across `Vane Search` (hover address bar), `Vane Quick Search` (`Ctrl+Space` with clickable `Esc` chip), `Vane Context`, `Vane Tab Actions`, `Vane History`, `Vane Downloads`, `Vane Plugins`, `Vane Menu`, and `Vane Status`.
- **Redesigned History & Downloads + Notification Bar:** Chronological date-grouped `vane://history` with live search, time-range pills, inline clear confirmation, per-row open/delete; full `vane://downloads` with file-type icons, sizes, status filters, **Open**, **Show in Folder**, and **Open Folder**; plus a floating bottom-right **Download Notification Bar**.
- **Multitasking Drag-to-Split:** Drag a tab onto the active webpage to blur it and drop into the **Left Half** or **Right Half**; resize panes with the `14px` center divider (`double-click` resets `50/50`) without `SWP_NOCOPYBITS` black flashes.
- **Multi-Process Chromium Engine (WebView2):** Strict `--site-per-process` site isolation, sandboxed per-site renderers, GPU rasterization, QUIC/HTTP3, Document Picture-in-Picture, unpacked Chromium MV2/MV3 extensions (uBlock Origin Lite default), Vane Shield, idle tab auto-sleep, DevTools (`F12`), and atomic session persistence.

## Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+Space` | Universal / active-site Quick Search launcher |
| `Ctrl+S` | Toggle sidebar |
| `Ctrl+K` / `Ctrl+L` | Focus floating / sidebar address bar |
| `Ctrl+T` / `Ctrl+Shift+T` / `Ctrl+W` | New tab / Reopen closed / Close tab |
| `Ctrl+Shift+N` | New Private tab |
| `Ctrl+R` / `F5` | Reload tab |
| `Alt+P` | Toggle Picture-in-Picture |
| `Ctrl+H` / `Ctrl+Shift+H` | History popover / Full History tab |
| `Ctrl+J` | Downloads popover |
| `Ctrl+,` | Settings window |
| `Ctrl+Shift+E` | Plugins popover |
| `Ctrl+\` | Toggle Split View |
| `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Zoom in / out / reset |
| `F11` | Maximize / Restore |
| `F12` | Developer Tools |

## Standalone App

Built release executable: `dist\Vane\Vane.exe` (keep `dist\Vane\extensions\` alongside it).

## Development

```powershell
cargo test --workspace
cargo build --release -p vane-app
```
