# Vane Production Execution Rules (`AGENTS.md`)

Every task touching **Vane** (`c:\Hide Project\Malice\vane`) MUST apply the installed skills and guidelines below automatically on every execution, before editing code and before shipping.

## 1. Mandatory Skill Activation Matrix

Activate (read `SKILL.md` for) the matching skills for the phase you are executing:

| Phase / Task Type | Required Skills | Source |
| :--- | :--- | :--- |
| **Define / Clarify / Spec** | `interview-me`, `idea-refine`, `spec-driven-development`, `constraint-driven-development` | `addy-agent-skills` |
| **Plan / Architecture** | `planning-and-task-breakdown`, `api-and-interface-design`, `source-driven-development`, `ponytail` | `addy-agent-skills`, `.agents/skills` |
| **Implement (Rust / Core / Engine)** | `incremental-implementation`, `test-driven-development`, `ponytail` | `addy-agent-skills`, `.agents/skills` |
| **UI, Layout, Typography, Glass, Copy, Motion** | `no-ai-design-slop`, `audit-ai-design-slop`, `antislop`, `antislop-ui`, `antislop-copywriting`, `antislop-human`, `impeccable`, `frontend-ui-engineering`, `accessibility-engineering` | `.agents/skills`, `addy-agent-skills` |
| **Visual Craft / Brand / Icons** | `beautiful-shadows`, `animation-systems`, `refract-liquid-glass`, `black-liquid-glass`, `segmented-field-menu`, `agency-grid-layout-minimal`, `logo-design` | `.agents/skills` |
| **Debug / Crash / Lag / Watchdog** | `debugging-and-error-recovery`, `performance-optimization`, `observability-and-instrumentation`, `browser-testing-with-devtools` | `addy-agent-skills` |
| **Large Logs / Context Efficiency** | `context-mode` MCP tools (`ctx_execute`, `ctx_batch_execute`, `ctx_search`, `ctx_fetch_and_index`), `ctx-doctor`, `ctx-stats` | `context-mode` |
| **Review / Security / Simplification** | `code-review-and-quality`, `code-simplification`, `security-and-hardening`, `doubt-driven-development`, `ponytail-review`, `antislop-code` | `addy-agent-skills`, `.agents/skills` |
| **Docs / Versioning / Packaging / Release** | `documentation-and-adrs`, `git-workflow-and-versioning`, `shipping-and-launch`, `github` | `addy-agent-skills`, `github` |

When inspecting UI design direction, also consult:
- `vane/DESIGN.md` (Vane tokens & guardrails)
- `../guidelines/design-md/apple/DESIGN.md` (Apple minimalism & hierarchy reference)
- `../guidelines/design-md/arc/DESIGN.md` (Arc sidebar & calm-tactile frame reference)

## 2. Hard Vane Production Guardrails

### Design System & Anti-Slop Floor
- **4pt / 8pt Grid:** Align padding, gaps, row heights, and button dimensions to `velements::GRID_*` (`4 / 8 / 12 / 16 / 20 / 24`).
- **5-Step Type Scale:** Use only `VTypeScale` (`11 / 12 / 13 / 15 / 20px`) in native `egui` UI. Never introduce CSS rules smaller than `11px` in `internal_pages.rs`.
- **Corner Radii:** Use `VRadius` (`6 / 8 / 12 / 16 / 999px`). Avoid double-border pill stacking; use `theme::paint_elevated_pill_with_stroke`.
- **Palette Cohesion:** Every surface (main shell, sidebar, Settings, popovers, internal pages) reads from the active `theme::Palette` (zero hardcoded legacy greys or disconnected themes).
- **Copy Discipline:** Zero prose em dashes, zero decorative arrows, zero uppercase eyebrow kickers above headings, zero fake hero-metric stat cards. Keep button labels single-line and plain English.
- **Motion & Accessibility:** Honor `reduce_motion` (`Smooth | None`) in native `vMotion` springs and include `@media (prefers-reduced-motion: reduce)` in every `vane://` internal page. Maintain keyboard focus states and >= 4.5:1 contrast.
- **Windows WGL Transparency Rule:** Never call `.with_transparent(true)` on `eframe 0.31` WGL OpenGL viewports on Windows (renders black `#000000`). Use `popups::make_popup_viewport_builder` / `make_resizable_popup_viewport_builder` with opaque `p.surface_elevated` and native `DWMWCP_ROUND`.

### Architecture & Product Truth
- **Default Engine:** Keep **Stable WebView2** as the default engine so Chrome Web Store extensions, PiP, DRM, and ClearType work seamlessly.
- **Preserved Modular Stack:** Keep 100% of experimental **`vEngine` CEF 158 OSR + `VaneSDK v0.5.0`** intact and opt-in in Settings. Keep **Vane AI disabled by default**.
- **Privacy & Vane Veil:** Keep **Vane Veil** clean (zero history, memory-only cookies wiped when the last Veil tab closes, **Google** search default, zero region/timezone/geolocation/proxy spoofing).
- **Attribution:** Credit **`Made by koiwaumare`** in About, `vane://settings`, and `docs/VANE_SDK.md`. Update both About version strings (`Version X.Y.Z · Made by koiwaumare` and `vEngine X.Y.Z`) whenever bumping versions.

### Build, Verify & Ship Gates (Every Execution)
1. **IDE Splice Guard:** Before and after editing `crates/vane-app/src/main.rs`, back up to scratch, compare SHA256, and check `git diff -- crates/vane-app/src/main.rs` for unexpected hunks (especially `btn_ctx` in `render_pane`).
2. **Tests & Zero Warnings:** Run `cargo test --workspace` and `cargo build --release -p vane-app -p vane-worker`. All tests must pass (`0 failed`) with **0 Rust compiler warnings**.
3. **Code Health (Fallow):** Run `fallow.cmd --root "c:\Hide Project\Malice\vane"` and verify exit code `0`.
4. **Package & Smoke Test:** Stop running `Vane`/`vEngineWorker`, run `scripts/package_release.ps1`, confirm `dist/Vane/Vane.exe` `FileVersion` matches `Cargo.toml`, launch it live against a real site, verify `ALIVE=True`, `WORKERS=0`, `WV2_VANE>=1`, and `NEW_CRASHES=0`, and leave it running for the user.
5. **Context Mode:** Route bulky build logs, long diffs, and doc fetches through `context-mode` MCP tools when available so the context window stays lean.
6. **Git & Release:** Verify `main.rs` hash again before committing; push `origin main` as its own command and publish the matching GitHub release when shipping.
