# Vane Browser v1.5.0 — Competitive Comparison & Startup Pitch

> **Built by koiwaumare** · Rust + vEngine (Chromium runtime) · Windows Desktop

---

## 1. Elevator Pitch

**Vane** is the calm, native-Rust desktop browser that replaces five bloated apps with one lightweight, privacy-first workspace. It pairs the speed and web compatibility of **vEngine (Chromium)** with a collapsible **40 px hover rail**, a **Safari-inspired minimalist Start Page**, **real docked Chromium DevTools**, **Vane Acoustics** (10-band spatial audio & up to 400% boost), **Vane PDF Studio** (pro multi-page editor integrated with Windows Explorer), **Vane Vault** (DPAPI-encrypted 2FA authenticator, passwords, and wallet), **Vane Command** (natural-language math & currency conversions in English/Indonesian), and focus-gated **Vane AI + Circle to Search**.

**One sentence:** *All the power of Chromium, the calm of Apple design, the efficiency of Rust — with zero telemetry and built-in tools no other browser ships together.*

---

## 2. The Problem Today

1. **Browser Chrome Bloat:** Users install separate extensions and desktop apps just to edit a PDF, boost quiet videos, generate 2FA codes, convert currency, and run visual search.
2. **Telemetry & Privacy Erosion:** Mainstream browsers monetize search history, inject shopping/AI popups, and sync sensitive credentials through proprietary clouds.
3. **Heavy Shells:** Electron/Node-based UIs and always-on sidebars waste hundreds of megabytes of RAM and steal horizontal screen real estate.
4. **Fragmented Windows Workflow:** Right-clicking a PDF in Windows Explorer forces users into slow Adobe readers or subscription PDF sites instead of opening directly in their browser's editor.

---

## 3. The Vane Solution & Architectural Moat

| Pillar | What Makes Vane Unique |
|---|---|
| **Native Rust Shell (`eframe` + `wry`)** | ~8.6 MB standalone executable, instant launch, crisp vector UI, zero Electron overhead. |
| **vEngine Multi-Process Isolation** | Per-site Chromium WebViews (`--site-per-process`), isolated Private contexts, GPU rasterization, zero-copy compositing, and QUIC. |
| **Calm Adaptive Chrome** | Full sidebar when organizing tabs/folders/groups, collapsing to a 40 px hover rail with unclipped tab previews, hover address bar with mouse context menu, and focus-gated **Vane AI** (never floats outside Vane). |
| **Integrated Pro Suite (Zero Subscriptions)** | Built-in **Vane PDF Studio** (Explorer `"Open with Vane PDF Studio"`), **Vane Acoustics** (`100%–400%` boost + spatial EQ + Auto-PiP), **Vane Vault** (DPAPI + RFC 6238 TOTP), and **Vane Command** (`100 ribu idr to usd how?`). |
| **Live Versioned Extensions** | Chrome Web Store CRX3 installer with automatic `_metadata` / `update_url` sanitization and generation-staged folders so updates never hit Windows file locks. |

---

## 4. Competitive Comparison Matrix

| Feature / Capability | **Vane v1.5.0** | **Google Chrome** | **Apple Safari** | **Arc** | **Microsoft Edge** | **Brave** | **Opera** | **Vivaldi** | **Firefox** |
|---|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|:---:|
| **Windows Native Shell** | **Rust (~8.6 MB)** | C++ (Heavy) | No Windows | Swift/Win (Heavy) | C++ (Heavy) | C++ | C++ | C++ / JS | C++ / Rust |
| **Engine Compatibility** | **vEngine (Chromium)** | Chromium | WebKit | Chromium | Chromium | Chromium | Chromium | Chromium | Gecko |
| **Collapsible 40px Hover Rail + Unclipped Previews** | **Yes** | No | No | Partial | No | No | No | Partial | No |
| **Chrome Web Store Extensions (MV3)** | **Yes (CRX3 + Unpacked)** | Yes | No | Yes | Yes | Yes | Partial | Yes | Own Store |
| **Default Official Ad Blocker** | **uBlock Origin Lite + Shield** | No | No | Partial | No | Brave Shields | Basic | Basic | No |
| **Built-in Multi-Page PDF Editor (Sign, Redact, Export)** | **Yes (Vane PDF Studio)** | Viewer only | Basic Markup | No | Basic Draw | No | No | No | Basic Form |
| **Explorer `"Open with"` PDF Editor Context Menu** | **Yes (Auto-registered)** | Viewer | macOS only | No | Viewer | No | No | No | Viewer |
| **Built-in Spatial Audio & 400% Volume Boost** | **Yes (Vane Acoustics)** | No | No | No | No | No | No | No | No |
| **Automatic PiP on Tab Switch** | **Yes** | Partial | No | Partial | No | No | Partial | No | Partial |
| **Encrypted 2FA Authenticator (TOTP) + Wallet** | **Yes (DPAPI Vane Vault)** | Passwords only | Passwords | No | Wallet | Crypto Wallet | Crypto | No | Passwords |
| **Natural-Language Currency & Math Bar** | **Yes (EN + ID)** | Basic Math | Basic | No | Basic | No | No | No | No |
| **Focus-Gated Floating AI + Circle to Search** | **Yes (Vane AI + Lens)** | Side Panel | No | Ask/Max | Copilot | Leo | Aria | No | No |
| **Real Docked Chromium DevTools** | **Yes (Live CDP + Pop Out)** | Yes | Web Inspector | Yes | Yes | Yes | Yes | Yes | Yes |
| **Zero-Telemetry Chrome** | **Yes (Local-First)** | No | Partial | No | No | Partial | No | Yes | Partial |
| **Custom RGB + Curated Theme Engine** | **Yes (Accent/Sidebar/Tabs/Handle)** | Basic | Minimal | Spaces | Basic | Basic | Themes | Yes | Themes |

---

## 5. Target Audience & Go-To-Market

1. **Developers & Power Users on Windows** — Want Arc-like focus + real docked Chromium DevTools + low RAM overhead + instant keyboard shortcuts (`Ctrl+Space`, `Ctrl+Shift+A`, `F12`, `Ctrl+\` Split View).
2. **Students & Knowledge Workers** — Save subscriptions by getting a full PDF signer/redactor/annotator, live currency/unit command bar, and distraction-free reading mode inside one app.
3. **Privacy-Conscious Media Listeners** — Watch YouTube/streaming with **Vane Acoustics** (3D spatial sound & 400% boost), Auto-PiP, **uBlock Origin Lite**, DoH DNS, and DPAPI-encrypted local Vault.
4. **Distribution Strategy:** Open GitHub releases (`koiwaumare/vane`), Windows portable/installer packaging, creator demos comparing RAM footprint + PDF Studio + Vane Acoustics side-by-side against Chrome/Edge/Arc.

---

## 6. Roadmap Ahead

- **v1.6:** Native bundled `pdf.js` assets (100% offline multi-layer PDF editing with zero CDN dependency), live interactive element picker overlay from docked DevTools, and extension popup action icons in the toolbar.
- **v2.0:** Optional end-to-end encrypted cross-device sync (self-hostable), standalone `Vane` installer with auto-updater and Windows Default Browser registration, and macOS/Linux builds.

---

*Vane Browser — Quietly faster. Privately yours. Made by **koiwaumare**.*
