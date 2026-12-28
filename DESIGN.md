# Vane Design System (v1.6.46)

## Philosophy

Vane is designed as a calm, focused desktop browser with clear visual hierarchy, predictable spacing, and disciplined surface contrast. Chrome stays quiet so webpages take center stage.

- **Energy:** Calm-Tactile (solid or tinted outer frame, crisp `1px` hairline rims, subtle layered elevation on floating pills and popovers).
- **Rhythm:** Asymmetric editorial layout (compact vertical sidebar or `40px` collapsible hover rail alongside an expansive rounded viewport, plus a centered `vane://newtab` start page).
- **Motion:** Fast, zero-bounce quintic deceleration curves (`0ms` instant hover response, crisp spring transitions, and full `prefers-reduced-motion` support across native UI and `vane://` internal pages).

## Brand Mark: Compass Cut

- **Mark:** Geometric `60°` `"V"` monogram sliced by a perpendicular `30°` airflow channel separating a directional **Vane Cobalt** (`#2563EB`) compass fin.
- **Colors:** Deep Slate body (`#151D33`), Vane Cobalt fin (`#2563EB`), Pure Porcelain app icon ground (`#FFFFFF`), Slate Rim hairline (`#CBD5E1`).
- **Windows Identity:** Multi-size `.ico` (`16`, `24`, `32`, `48`, `64`, `256`) and PE `VERSIONINFO` compiled via `build.rs`, explicit `AppUserModelID` (`Vane.Browser.Desktop`), and `WM_SETICON` binding so Task Manager, Volume Mixer, Alt-Tab, and Taskbar recognize Vane natively.

## Spacing, Typography & Radius Tokens

All native views (`crates/vane-app/src/velements.rs`) and `vane://` internal pages share one strict token scale:

- **Grid:** `4pt` / `8pt` rhythm (`GRID_1 = 4`, `GRID_2 = 8`, `GRID_3 = 12`, `GRID_4 = 16`, `GRID_6 = 24`).
- **Type Scale (`VTypeScale`):** `11px` (micro/badges), `12px` (labels/tabs), `13px` (body/controls), `15px` (section titles), `20px` (page headings).
- **Corner Radii (`VRadius`):** `6px` (micro chips), `8px` (buttons/inputs/tabs), `12px` (cards/popovers), `16px` (detached suggestion sheets), `999px` (capsule search pills and toggles).

## Themes & Surface Materials

### Dark Mode: Obsidian-Graphite Hybrid

| Token | Hex | Role |
| --- | --- | --- |
| Canvas | `#0E1013` | Deep neutral backdrop |
| Sidebar / Chrome | `#121418` | Outer frame and vertical tab rail |
| Elevated Popups / Cards | `#1C1F24` | Floating menus, dialogs, and content cards |
| Interactive Controls | `#252930` | Matte button and row surfaces |
| Border / Hairline | `#2F343E` | Subtle `1px` separation |
| Primary Ink | `#F4F6FA` | High-contrast body text |
| Muted Ink | `#97A0AE` | Secondary metadata and shortcuts |

Saved light custom sidebar, tab, or handle colors automatically adapt to dark luminance via `adapt_color_for_dark_surface()` to maintain readable contrast.

### Button & Surface Material Studio

Users can switch materials live in **Settings -> Appearance** (`ButtonMaterialStyle`):

- **Liquid Glass:** Specular dome sheen, bright curved top lip, and click-origin press wave.
- **Windows Fluent:** Crisp Windows translucent elevation with subtle top rim.
- **Opaque Matte:** Calm matte Vane surfaces with crisp hairline borders.
- **Material You:** Soft tonal containers derived from the active accent color.

## Native Rounded Popups & Window Compositing

- Every floating popup (`Vane Search`, `Vane Quick Search`, `Vane Context`, `Vane Tab Actions`, `Vane History`, `Vane Bookmarks`, `Vane Downloads`, `Vane Plugins`, `Vane Menu`, `Vane Suggestions`, `Vane Acoustics`, `Vane Capture`, `Vane Shield`, `Vane New Folder`) uses `.with_transparent(false)` paired with Windows 11 `DWMWCP_ROUND` and `DWMWA_BORDER_COLOR` (`configure_child_popup_frame`).
- Avoid `.with_transparent(true)` on `eframe 0.31` WGL OpenGL viewports on Windows, as WGL clears transparent alpha to solid `#000000`.
- Internal `vane://` pages honor `::selection`, `caret-color`, `:focus-visible`, unified `6px` rounded scrollbars, `data-theme`, `data-material`, and `@media (prefers-reduced-motion: reduce)`.
