# VaneSDK (`v0.2.0`) — Pure-Rust Browser Platform SDK

`crates/vane-sdk` is Vane's own modular, pure-Rust SDK powering the **`VaneOS → vEngine → VaneSDK → vModulo`** stack. It is designed to run standard browser operations natively in Rust with zero external browser-engine dependencies, high efficiency, and clear upgrade milestones.

---

## Architecture Layers (`v0.2.0` — Milestone 2)

| Module | Purpose | Current Capabilities (`v0.2.0`) |
| --- | --- | --- |
| `vane_sdk::net` | `vNet` Transport | WinHTTP TLS 1.2/1.3, HTTP/2 negotiation, desktop User-Agent, automatic Gzip/Deflate + pure-Rust `flate2` fallback, post-redirect `final_url`, RFC 6265 cookie jar (disabled in private mode), 24 MB LRU subresource cache, Cloudflare DoH JSON lookup |
| `vane_sdk::dom` | `vHTML5` Arena DOM | Fast arena tree builder, full HTML5 entity decoding (named + decimal + hex), void elements, implicit auto-closing (`<p>`, `<li>`, `<td>`, `<tr>`, `<option>`), `<style>` preservation, `<link rel="stylesheet">` extraction |
| `vane_sdk::css` | `vCSS` Cascade | Hex/RGB/RGBA/named color parser, comment & `@`-rule handling, `(id, class, tag)` specificity cascade, inline `style="..."` precedence, `display: none` pruning, luminance contrast checks |
| `vane_sdk::layout` | `vLayout` (**`taffy`**) | Real CSS Flexbox (`compute_hero_flex_layout`) & responsive CSS Grid (`compute_card_grid_layout`, 1–4 columns) powered by `taffy 0.7` |
| `vane_sdk::media` | Image & Vector Stack | Pure-Rust PNG, **WebP**, **GIF** (`image`), JPEG (`zune-jpeg`), and **SVG rasterization (`resvg` + `tiny-skia`)** into unpremultiplied RGBA8 GPU textures |
| `vane_sdk::hydrate` | SPA Hydration | Balanced JSON extractor + **YouTube** (`ytInitialPlayerResponse` + `ytInitialData` watch hero, search bar & related video grid), **Next.js** (`__NEXT_DATA__`), and **OpenGraph / JSON-LD** hydrators |
| `vane_sdk::render` | `vRenderM` Pipeline | Concurrent CSS + image fetcher (`std::thread::scope`, up to 16 assets), rich display list (`NavBar`, `MediaHero`, `CardGrid`, `Heading`, inline `Paragraph` spans/links, `Image`, interactive GET/POST `Form`, `Table`, `ListItem`, `Code`, `Quote`, `Divider`), live telemetry |
| `vane_sdk::plugin` | SDK Contract | `VANE_SDK_VERSION`, `VaneCapability`, `VaneModuleInfo`, `VaneModule` trait |

---

## Pure-Rust Roadmap

- **Milestone 1 (Shipped in Vane `v1.6.9`):** `VaneSDK v0.1.0` — TLS 1.2/1.3 + HTTP/2 + Gzip/Deflate + Cookie Jar + DoH + LRU Cache, `vHTML5` arena DOM, `vCSS` cascade, PNG/JPEG decoding, rich `vRenderM` display list, interactive GET/POST forms, and tables.
- **Milestone 2 (Shipped in Vane `v1.6.10`):** `VaneSDK v0.2.0` — **`taffy`** CSS Flexbox/Grid layout, **`resvg`** SVG vector rasterization, **WebP/GIF** codecs, and **SPA Hydration** (YouTube Watch/Search/Home, Next.js, OpenGraph / JSON-LD).
- **Milestone 3 (Next):** `vJS` JavaScript engine (`boa_engine` pure Rust or `rquickjs`) bound to core DOM APIs (`document`, `window`, `querySelector`, `fetch`, `addEventListener`, `localStorage`).
- **Milestone 4:** Native `vMedia` video/audio demux & decode pipeline routing directly into Vane Acoustics (`cpal` + DSP).

---

Made by **koiwaumare**.
