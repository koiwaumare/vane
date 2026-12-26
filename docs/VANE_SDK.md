# VaneSDK (`v0.1.0`) — Pure-Rust Browser Platform SDK

`crates/vane-sdk` is Vane's own modular, pure-Rust SDK powering the **`VaneOS → vEngine → VaneSDK → vModulo`** stack. It is designed to run standard browser operations natively in Rust with zero external browser-engine dependencies, high efficiency, and clear upgrade milestones.

---

## Architecture Layers

| Module | Purpose | Current Capabilities (`v0.1.0`) |
| --- | --- | --- |
| `vane_sdk::net` | `vNet` Transport | WinHTTP TLS 1.2/1.3, HTTP/2 negotiation, desktop User-Agent, automatic Gzip/Deflate + pure-Rust `flate2` fallback, post-redirect `final_url`, RFC 6265 cookie jar (disabled in private mode), bounded LRU subresource cache (24 MB / 64 entries), Cloudflare DoH JSON lookup |
| `vane_sdk::dom` | `vHTML5` Arena DOM | Fast arena tree builder, full HTML5 entity decoding (named + decimal + hex), void elements, implicit auto-closing (`<p>`, `<li>`, `<td>`, `<tr>`, `<option>`), `<style>` preservation, `<link rel="stylesheet">` extraction |
| `vane_sdk::css` | `vCSS` Cascade | Hex/RGB/RGBA/named color parser, comment & `@`-rule handling, `(id, class, tag)` specificity cascade, inline `style="..."` precedence, `display: none` pruning, luminance contrast checks |
| `vane_sdk::media` | Image Codec | Pure-Rust PNG (`image`) & JPEG (`zune-jpeg`) decoder with automatic downscaling to RGBA8 textures |
| `vane_sdk::render` | `vRenderM` Pipeline | Concurrent CSS + image fetcher (`std::thread::scope`), rich display list (`NavBar`, `Heading`, inline `Paragraph` spans/links, `Image`, interactive GET/POST `Form`, `Table`, `ListItem`, `Code`, `Quote`, `Divider`), live telemetry |
| `vane_sdk::plugin` | SDK Contract | `VANE_SDK_VERSION`, `VaneCapability`, `VaneModuleInfo`, `VaneModule` trait for third-party or internal `vModulo` extensions |

---

## Quick Usage

```rust
use std::sync::Arc;
use vane_sdk::{VNetClient, VNetRequest, VRenderPipeline};

let net = Arc::new(VNetClient::new());
let pipeline = VRenderPipeline::new(net);
let doc = pipeline.fetch_and_render(VNetRequest::get("https://example.com/"));

assert_eq!(doc.status_code, 200);
println!("{} — {} DOM nodes, {} CSS rules, {} images",
    doc.title, doc.dom_nodes, doc.css_rules, doc.images_loaded);
```

---

## Pure-Rust Roadmap

- **Milestone 1 (Shipped in Vane `v1.6.9`):** `VaneSDK v0.1.0` — real TLS 1.2/1.3 + HTTP/2 + Gzip/Deflate + Cookie Jar + DoH + LRU Cache, `vHTML5` arena DOM, `vCSS` cascade, PNG/JPEG decoding, rich `vRenderM` display list, interactive GET/POST forms, and tables.
- **Milestone 2 (Next):** `taffy` CSS Flexbox/Grid box layout + `tiny-skia` software/GPU vector compositor + SVG (`resvg`) + WebP/GIF codecs + `cosmic-text` font shaping.
- **Milestone 3:** `vJS` JavaScript engine (`boa_engine` pure Rust or `rquickjs`) bound to core DOM APIs (`document`, `window`, `fetch`, `addEventListener`, `localStorage`).
- **Milestone 4:** Native `vMedia` video/audio demux & decode pipeline routing directly into Vane Acoustics (`cpal` + DSP).

---

Made by **koiwaumare**.
