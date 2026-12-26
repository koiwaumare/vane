# VaneSDK (`v0.3.0`) — Pure-Rust Browser Platform SDK

`crates/vane-sdk` is Vane's own modular, pure-Rust SDK powering the **`VaneOS → vEngine → VaneSDK → vModulo`** stack. It runs standard browser operations natively in Rust with zero external browser-engine dependencies.

---

## Architecture Layers (`v0.3.0` — Milestone 3)

| Module | Purpose | Current Capabilities (`v0.3.0`) |
| --- | --- | --- |
| `vane_sdk::net` | `vNet` Transport | WinHTTP TLS 1.2/1.3, HTTP/2 negotiation, desktop User-Agent, automatic Gzip/Deflate + pure-Rust `flate2` fallback, post-redirect `final_url`, RFC 6265 cookie jar (skipped in private mode), 24 MB LRU subresource cache, Cloudflare DoH JSON lookup |
| `vane_sdk::dom` | `vHTML5` Arena DOM | Fast arena tree builder, full HTML5 entity decoding, void elements, implicit auto-closing, `<style>` & inline `<script>` preservation, live DOM query/mutation APIs (`find_by_id`, `find_first_selector`, `find_all_selector`, `set_text_content`, `set_inner_html`, `create_detached_element`, `attach_child`, `set_title`) |
| `vane_sdk::css` | `vCSS` Cascade | Hex/RGB/RGBA/named color parser, comment & `@`-rule handling, `(id, class, tag)` specificity cascade, inline `style="..."` precedence, `display: none` pruning, luminance contrast checks |
| `vane_sdk::js` | **`vJS` (`boa_engine`)** | 100% pure-Rust ECMAScript runtime with loop-iteration (`150k`) & recursion (`128`) limits, DOM bridge (`document`, `window`, `console`, `location`, `navigator`, `localStorage`, `sessionStorage`, `setTimeout`, `queueMicrotask`), automatic inline `<script>` execution, and interactive **vJS Console REPL** |
| `vane_sdk::layout` | `vLayout` (**`taffy`**) | Real CSS Flexbox (`compute_hero_flex_layout`) & responsive CSS Grid (`compute_card_grid_layout`, 1–4 columns) powered by `taffy 0.7` |
| `vane_sdk::media` | Image & Vector Stack | Pure-Rust PNG, WebP, GIF (`image`), JPEG (`zune-jpeg`), and SVG rasterization (`resvg` + `tiny-skia`) into unpremultiplied RGBA8 GPU textures |
| `vane_sdk::hydrate` | SPA Hydration | Balanced JSON extractor + **YouTube** (`ytInitialPlayerResponse` + `ytInitialData` including `lockupViewModel` channel/views/duration badges), **Next.js** (`__NEXT_DATA__`), and **OpenGraph / JSON-LD** hydrators |
| `vane_sdk::render` | `vRenderM` Pipeline | Runs `vJS` before CSS/display list build, fetches CSS & up to 16 images concurrently, builds rich display lists (`NavBar`, `MediaHero`, `CardGrid`, `Heading`, inline `Paragraph`, `Image`, GET/POST `Form`, `Table`, `ListItem`, `Code`, `Quote`, `Divider`) |
| `vane_sdk::plugin` | SDK Contract | `VANE_SDK_VERSION`, `VaneCapability`, `VaneModuleInfo`, `VaneModule` trait |

---

## Pure-Rust Roadmap

- **Milestone 1 (Vane `v1.6.9`):** `VaneSDK v0.1.0` — TLS 1.2/1.3, HTTP/2, Gzip/Deflate, Cookies, DoH, LRU Cache, `vHTML5`, `vCSS`, PNG/JPEG, forms & tables.
- **Milestone 2 (Vane `v1.6.10`):** `VaneSDK v0.2.0` — `taffy` Flex/Grid, `resvg` SVG, WebP/GIF, SPA Hydration (YouTube / Next.js / OpenGraph / JSON-LD).
- **Milestone 3 (Shipped in Vane `v1.6.11`):** `VaneSDK v0.3.0` — pure-Rust **`vJS` (`boa_engine 0.20`)** runtime, Web/DOM APIs, loop-safe sandboxing, and interactive **`vJS Console`** REPL inside `vRenderM Native`.
- **Milestone 4 (Next):** Native `vMedia` video/audio demux & decode pipeline routing directly into Vane Acoustics (`cpal` + DSP).

---

Made by **koiwaumare**.
