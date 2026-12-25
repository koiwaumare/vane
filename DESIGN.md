# Vane Design System (v0.9.0)

## Design Read

Calm-focused Arc-inspired desktop browser built on Microsoft Edge WebView2 (Chromium).

- **ENERGY:** Calm-Tactile (solid hue-tinted frame, crisp `1px` borders, soft layered offset shadows on floating pills and popovers).
- **RHYTHM:** Asymmetric Editorial (compact left sidebar + expansive rounded webpage viewport; serene centered `vane://newtab`).
- **MOTION:** Playful-Snappy Arc (`90ms` ease-out hover enter, `170ms` ease-in hover exit, `220ms` ease-out entrances, `150ms` ease-in exits, subtle `ease-out-back` bounce on Pip logo and bookmark star).

## Brand Mark: Vane Aerofoil Monogram

- **Mark:** Geometric folded-ribbon `V` housed inside a Midnight Slate (`#0E1525`) rounded squircle with a crisp `1px` rim (`#243554`). Left primary blade in Cobalt (`#3B6CF5`), right ascending blade in luminous sky-blue (`#7AA7FF`), inner fold-overlap crest (`#AFCBFF`).
- **Windows OS Identity:** Multi-size `.ico` (`16`, `24`, `32`, `48`, `64`, `256` PNG payloads) + PE `VERSIONINFO` (`ProductName: Vane`, `FileDescription: Vane Browser`, `FileVersion: 0.9.0.0`) compiled by `build.rs` / `rc.exe`, explicit `AppUserModelID` (`Vane.Browser.Desktop`), and `WM_SETICON` binding so Task Manager, Volume Mixer, Alt-Tab, and Taskbar recognize Vane natively.
- **Internal Pages & Sidebar:** Matching geometric SVG and egui painter marks.

## Arc Accent Frame Themes

All 5 accents work in both **Light (`Paper`, Default)** and **Dark (`Ink`)** modes. Secondary text (`ink_muted`) is hue-tinted from the frame hue to stay >= 4.5:1.

| Accent | Light Frame | Light Accent | Dark Frame | Dark Accent |
| --- | --- | --- | --- | --- |
| **Cloud** (default) | `#E6EEFA` | `#3B6CF5` | `#121A28` | `#6699FF` |
| **Blossom** | `#FAE8EE` | `#D94E7A` | `#24141B` | `#F2799F` |
| **Sage** | `#E4F2EC` | `#228B65` | `#111F1A` | `#47C496` |
| **Lavender** | `#EEEAFA` | `#6D56D6` | `#1A1629` | `#9A86F2` |
| **Paper** | `#F1F2F5` | `#2E3544` | `#17191F` | `#D5DBE6` |

## Layout & Interactions (v0.8.0)

- **Seamless Solid Frame:** Sidebar, `6px` splitter, collapsed `40px` rail, and `CentralPanel` outer bezel share `frame_bg` with `clear_color()` matched.
- **Unified Native Rounded Floating Popups:** Every floating popup (`Vane Search`, `Vane Quick Search`, `Vane Context`, `Vane Tab Actions`, `Vane History`, `Vane Downloads`, `Vane Plugins`, `Vane Menu`, `Vane Suggestions`, `Vane Status`, `Vane Download`) uses `.with_transparent(false)` + native Windows 11 `DWMWCP_ROUND` + `DWMWA_BORDER_COLOR` (`configure_child_popup_frame`) with an edge-to-edge `p.surface_elevated` background — hardware anti-aliased rounded corners, native soft drop shadow, zero nested box-in-box, and zero `#000000` black borders on WGL.
- **Zero-Glitch Resize & Hover Mode:** Main window runs opaque (`.with_transparent(false)`), sidebar ↔ `40px` rail switches cleanly in 1 frame with no fake transition skeleton thrashing WebView2 HWNDs, and `set_bounds_sync` calls `view.set_bounds` on a 32ms resize cadence during active splitter/sidebar drags (with exact final snap on release).
- **Tab Groups & Redesigned Sidebar:** Smooth `17px` capsule address pill, color-coded collapsible Tab Groups with vertical color rail and drag-to-group, top 3-dot window drag strip, bottom **Downloads** dock button with active indicator, and expanded **Media Pipe + PiP** card (`Alt+P`, seek bar).
- **Collapsed `40px` Rail:** Unobstructed Min / Max / Close buttons, synchronous Win32 `SendMessageW` drag on the middle 3-dot grip pill (double-click maximizes/restores), compact media/PiP control, and transparent rounded `...` menu.
- **History, Downloads & Notification Bar:** Chronological date-grouped `vane://history` with live search, time-range pills, inline clear confirmation, and per-row remove; full `vane://downloads` with file-type icons, sizes, status filters, **Open**, **Show in Folder**, and **Open Folder**; plus bottom-right floating **Download Notification Bar**.
- **Multitasking Drag-to-Split:** Dragging any tab over the active webpage blurs it and shows a translucent Left/Right drop overlay. Active Split View resizes smoothly without `SWP_NOCOPYBITS` black flashes.

## Guardrails

- Always consult the reference guidelines in `c:\Hide Project\Malice\guidelines\` (Apple, Arc, Anti-Slop, Impeccable craft floor) before executing UI or feature changes.
- Never use `.with_transparent(true)` on `eframe 0.31` WGL OpenGL viewports on Windows (WGL renders transparent clear pixels as solid `#000000`). Use `.with_transparent(false)` + native `DWMWCP_ROUND` (`configure_child_popup_frame`).
- Zero fake glassmorphism, zero hero-metric stat cards, zero kicker/eyebrow labels above headings.
- Zero em dashes, zero decorative arrows, zero dead controls.
- Full browser-surface theming on `vane://` pages (`::selection`, `caret-color`, `:focus-visible`, custom scrollbars, `prefers-reduced-motion`).
