//! `vEngine` — Real Open-Source Chromium/CEF 158 Windowless OSR Core for `VaneOS`.
//!
//! Renders **every website natively** (Blink + V8 + Skia + WebGL/WebGPU + VP9/AV1/Opus
//! HTML5 video + Chrome DevTools) into an RGBA8 framebuffer painted directly inside
//! Vane's `egui` shell (`vElements`) with **zero `msedgewebview2.exe`** and zero black
//! resize glitches, while fixing Chromium's biggest gaps in pure Rust:
//! - **`vShield` Network-Level Adblock**: `ResourceRequestHandler::on_before_resource_load`
//!   cancels ad/tracker requests **before Chromium opens a socket** (Manifest V3 immune).
//! - **`vAudio` Acoustics DSP Pipe**: `AudioHandler::on_audio_stream_packet` routes raw
//!   PCM straight into `VaneAudioDspOutput` (10-band EQ, preamp boost, stereo width,
//!   380 µs binaural ITD spatial stage, soft limiter) + 32-band FFT visualizer.
//! - **Ephemeral Private Contexts**: Private tabs run in an in-memory `RequestContext`
//!   with empty `cache_path` (zero cookies/cache written to disk).
//! - **Branded Subprocess (`vEngineWorker.exe`)**: Zero Microsoft WebView2 process names.

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock, RwLock};
use std::time::{Duration, Instant};

use cef::rc::Rc as _;
use cef::{
    api_hash, browser_host_create_browser, dictionary_value_create, initialize, post_task,
    request_context_create_context, shutdown, value_create, wrap_app, wrap_audio_handler,
    wrap_browser_process_handler, wrap_client, wrap_context_menu_handler, wrap_display_handler,
    wrap_download_handler, wrap_life_span_handler, wrap_load_handler, wrap_render_handler,
    wrap_request_handler, wrap_resource_request_handler, wrap_task, App, AudioHandler,
    AudioParameters, BeforeDownloadCallback, Browser, BrowserProcessHandler, BrowserSettings,
    Callback, CefString, CefStringList, ChannelLayout, Client, CommandLine, ContextMenuHandler,
    ContextMenuParams, CursorInfo, CursorType, DictionaryValue, DisplayHandler, DownloadHandler,
    DownloadItem, DownloadItemCallback, Frame, ImplApp, ImplAudioHandler,
    ImplBeforeDownloadCallback, ImplBrowser, ImplBrowserHost, ImplBrowserProcessHandler,
    ImplClient, ImplCommandLine, ImplContextMenuHandler, ImplContextMenuParams,
    ImplDictionaryValue, ImplDisplayHandler, ImplDownloadHandler, ImplDownloadItem, ImplFrame,
    ImplLifeSpanHandler, ImplLoadHandler, ImplMenuModel, ImplRenderHandler, ImplRequest,
    ImplPreferenceManager, ImplRequestHandler, ImplResourceRequestHandler, ImplTask, ImplValue,
    KeyEvent, KeyEventType, LifeSpanHandler, LoadHandler, LogSeverity, MenuModel, MouseEvent,
    PaintElementType, PopupFeatures, Rect, RenderHandler, Request, RequestContext,
    RequestContextSettings, RequestHandler, ResourceRequestHandler, ReturnValue, ScreenInfo,
    Settings, State, Task, ThreadId, TransitionType, WindowInfo, WindowOpenDisposition, WrapApp,
    WrapAudioHandler, WrapBrowserProcessHandler, WrapClient, WrapContextMenuHandler,
    WrapDisplayHandler, WrapDownloadHandler, WrapLifeSpanHandler, WrapLoadHandler,
    WrapRenderHandler, WrapRequestHandler, WrapResourceRequestHandler, WrapTask,
};

use vane_core::{extract_host, DnsProvider, VeilRegion};
pub use vane_sdk::{ShieldCategory, ShieldMode, VaneShieldEngine};

use crate::audio_viz::{AudioSpectrumCapture, VaneAudioDspConfig, VaneAudioDspOutput, VaneAudioDspProcessor};

/// Private-only (**Vane Veil**) network & virtual region configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VeilNetworkConfig {
    pub region: VeilRegion,
    pub proxy_url: String,
}

impl Default for VeilNetworkConfig {
    fn default() -> Self {
        Self {
            region: VeilRegion::Switzerland,
            proxy_url: String::new(),
        }
    }
}

/// Rewrites localized Google search URLs (`google.co.id`, etc.) to global NCR Google
/// with the selected Veil region's `gl` code — avoiding redirect loops if `ncr=1` is present.
pub fn rewrite_google_url_for_veil(raw_url: &str, region: VeilRegion) -> Option<String> {
    if region == VeilRegion::Off {
        return None;
    }
    let parsed = url::Url::parse(raw_url.trim()).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    let is_google = (host == "google.com"
        || host == "www.google.com"
        || host.starts_with("www.google.")
        || host.starts_with("google."))
        && !host.contains("apis.")
        && !host.contains("accounts.")
        && !host.contains("mail.")
        && !host.contains("drive.")
        && !host.contains("docs.")
        && !host.contains("lens.")
        && !host.contains("gemini.")
        && !host.contains("chromewebstore.");
    if !is_google || !parsed.path().starts_with("/search") {
        return None;
    }
    let q_val = parsed
        .query_pairs()
        .find(|(k, _)| k == "q")
        .map(|(_, v)| v.into_owned())?;
    let has_ncr = parsed.query_pairs().any(|(k, v)| k == "ncr" && v == "1");
    let cur_gl = parsed
        .query_pairs()
        .find(|(k, _)| k == "gl")
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default();
    if host == "www.google.com" && has_ncr && cur_gl == region.gl_code() {
        return None;
    }
    let encoded: String = url::form_urlencoded::byte_serialize(q_val.as_bytes()).collect();
    Some(format!(
        "https://www.google.com/search?q={encoded}&gl={}&hl=en&pws=0&safe=off&ncr=1",
        region.gl_code()
    ))
}

pub(crate) fn build_veil_spoof_js(region: VeilRegion) -> Option<String> {
    let (lat, lon) = region.coords()?;
    let tz = region.timezone();
    Some(format!(
        r#"(function(){{
  if(window.__vaneVeilSpoofed==="{id}")return;
  window.__vaneVeilSpoofed="{id}";
  try{{
    const fakePos={{coords:{{latitude:{lat},longitude:{lon},accuracy:18,altitude:null,altitudeAccuracy:null,heading:null,speed:null}},timestamp:Date.now()}};
    if(navigator.geolocation){{
      navigator.geolocation.getCurrentPosition=function(ok){{if(typeof ok==="function")setTimeout(function(){{ok(fakePos);}},12);}};
      navigator.geolocation.watchPosition=function(ok){{if(typeof ok==="function")setTimeout(function(){{ok(fakePos);}},12);return 1;}};
      navigator.geolocation.clearWatch=function(){{}};
    }}
  }}catch(_){{}}
  try{{
    const origRO=Intl.DateTimeFormat.prototype.resolvedOptions;
    Intl.DateTimeFormat.prototype.resolvedOptions=function(){{
      const r=origRO.apply(this,arguments);
      try{{r.timeZone="{tz}";}}catch(_){{}}
      return r;
    }};
  }}catch(_){{}}
}})();"#,
        id = region.id(),
        lat = lat,
        lon = lon,
        tz = tz
    ))
}

fn build_cosmetic_inject_js(css: &str) -> String {
    let json = serde_json::to_string(css).unwrap_or_else(|_| "\"\"".to_string());
    format!(
        r#"(function(){{try{{let s=document.getElementById("__vane_shield_cosmetics__");if(!s){{s=document.createElement("style");s.id="__vane_shield_cosmetics__";(document.head||document.documentElement).appendChild(s);}}s.textContent={json};}}catch(_){{}}}})();"#,
    )
}

const VANE_MEDIA_OBSERVER_JS: &str = r#"(function(){
  if (window.__vaneMediaObsV1) return;
  window.__vaneMediaObsV1 = true;
  function pickEl() {
    var vids = Array.prototype.slice.call(document.querySelectorAll("video"));
    for (var i = 0; i < vids.length; i++) {
      if (!vids[i].paused && !vids[i].ended && vids[i].readyState > 0) return { el: vids[i], isVideo: true };
    }
    var best = null, bestArea = 0;
    for (var j = 0; j < vids.length; j++) {
      var r = vids[j].getBoundingClientRect();
      var area = r.width * r.height;
      if (area > bestArea) { bestArea = area; best = vids[j]; }
    }
    if (best) return { el: best, isVideo: true };
    var auds = Array.prototype.slice.call(document.querySelectorAll("audio"));
    for (var k = 0; k < auds.length; k++) {
      if (!auds[k].paused && !auds[k].ended) return { el: auds[k], isVideo: false };
    }
    if (auds.length > 0) return { el: auds[0], isVideo: false };
    return null;
  }
  function report() {
    try {
      var p = pickEl();
      if (!p) return;
      var el = p.el;
      var title = document.title || "";
      var artist = location.hostname.replace(/^www\./, "");
      if (navigator.mediaSession && navigator.mediaSession.metadata) {
        if (navigator.mediaSession.metadata.title) title = navigator.mediaSession.metadata.title;
        if (navigator.mediaSession.metadata.artist) artist = navigator.mediaSession.metadata.artist;
      }
      var dur = (isFinite(el.duration) && el.duration > 0) ? el.duration : 0;
      var cur = (isFinite(el.currentTime) && el.currentTime >= 0) ? el.currentTime : 0;
      console.log("__VANE_MEDIA__:" + JSON.stringify({
        playing: !el.paused && !el.ended,
        has_video: p.isVideo && el.readyState >= 0,
        muted: !!el.muted || el.volume === 0,
        current_time: cur,
        duration: dur,
        title: title,
        artist: artist
      }));
    } catch (_) {}
  }
  var bound = new WeakSet();
  function attach() {
    try {
      var els = document.querySelectorAll("video, audio");
      for (var i = 0; i < els.length; i++) {
        var el = els[i];
        if (bound.has(el)) continue;
        bound.add(el);
        ["play", "pause", "ended", "volumechange", "loadedmetadata", "durationchange"].forEach(function(ev) {
          el.addEventListener(ev, report, { passive: true });
        });
      }
    } catch (_) {}
  }
  attach();
  report();
  setInterval(function() {
    attach();
    var p = pickEl();
    if (p && !p.el.paused && !p.el.ended) report();
  }, 1000);
})();"#;

/// Validates and filters unpacked Chrome extension folders containing valid `manifest.json`.
pub fn collect_valid_extension_dirs(dirs: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for dir in dirs {
        let manifest = dir.join("manifest.json");
        if !manifest.is_file() {
            continue;
        }
        if let Ok(raw) = std::fs::read_to_string(&manifest) {
            if serde_json::from_str::<serde_json::Value>(&raw).is_ok() {
                out.push(dir.clone());
            }
        }
    }
    out
}

/// Frame update returned by `CefOsrManager::take_frame_update_into`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefFrameUpdate {
    Full {
        width: u32,
        height: u32,
        generation: u64,
    },
    Partial {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
        generation: u64,
    },
}

/// Detects the primary Windows monitor's native refresh rate (`60..=144` Hz).
#[cfg(target_os = "windows")]
pub fn detect_monitor_refresh_hz() -> u32 {
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplaySettingsW, DEVMODEW, ENUM_CURRENT_SETTINGS,
    };
    unsafe {
        let mut dm: DEVMODEW = std::mem::zeroed();
        dm.dmSize = std::mem::size_of::<DEVMODEW>() as u16;
        if EnumDisplaySettingsW(std::ptr::null(), ENUM_CURRENT_SETTINGS, &mut dm) != 0 {
            let hz = dm.dmDisplayFrequency;
            if (30..=240).contains(&hz) {
                return hz.clamp(60, 144);
            }
        }
    }
    60
}

#[cfg(not(target_os = "windows"))]
pub fn detect_monitor_refresh_hz() -> u32 {
    60
}

/// Default Chromium-158-compatible desktop User-Agent so YouTube/Google/Gmail serve full desktop UI.
pub const VENGINE_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36";

/// Finds the directory containing `libcef.dll` for both `Vane.exe` and `vEngineWorker.exe`.
pub fn find_cef_runtime_dir() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("runtime").join("cef"));
            candidates.push(dir.to_path_buf());
        }
    }
    for var in ["VANE_CEF_DIR", "CEF_PATH"] {
        if let Ok(val) = std::env::var(var) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                candidates.push(PathBuf::from(trimmed));
            }
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        candidates.push(PathBuf::from(profile).join(".local").join("share").join("cef"));
    }
    candidates.into_iter().find(|p| p.join("libcef.dll").is_file())
}

/// Calls Win32 `SetDllDirectoryW` so delay-loaded `libcef.dll` resolves cleanly from `runtime\cef\`.
#[cfg(target_os = "windows")]
pub fn prepare_cef_dll_directory() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStrExt;
    let dir = find_cef_runtime_dir()?;
    let wide: Vec<u16> = dir
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        windows_sys::Win32::System::LibraryLoader::SetDllDirectoryW(wide.as_ptr());
    }
    Some(dir)
}

#[cfg(not(target_os = "windows"))]
pub fn prepare_cef_dll_directory() -> Option<PathBuf> {
    find_cef_runtime_dir()
}

pub use cef::MouseButtonType;

/// Cursor shapes forwarded from Chromium to `egui::CursorIcon`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CefCursorKind {
    Default,
    Pointer,
    Text,
    Crosshair,
    Wait,
    NotAllowed,
    ResizeH,
    ResizeV,
    Move,
}

impl From<CursorType> for CefCursorKind {
    fn from(c: CursorType) -> Self {
        if c == CursorType::HAND {
            Self::Pointer
        } else if c == CursorType::IBEAM {
            Self::Text
        } else if c == CursorType::CROSS {
            Self::Crosshair
        } else if c == CursorType::WAIT {
            Self::Wait
        } else if c == CursorType::POINTER {
            Self::Default
        } else {
            Self::Default
        }
    }
}

/// Events emitted asynchronously from CEF's UI/IO threads back to `VaneApp`.
#[derive(Debug, Clone)]
pub enum CefEvent {
    TitleChanged { tab_id: u64, title: String },
    UrlChanged { tab_id: u64, url: String },
    FaviconChanged { tab_id: u64, urls: Vec<String> },
    CursorChanged { tab_id: u64, cursor: CefCursorKind },
    LoadProgress { tab_id: u64, progress: f32 },
    LoadingState {
        tab_id: u64,
        is_loading: bool,
        can_go_back: bool,
        can_go_forward: bool,
    },
    ConsoleMessage {
        tab_id: u64,
        level: String,
        message: String,
        source: String,
        line: i32,
    },
    Blocked {
        tab_id: u64,
        site_host: String,
        url: String,
        host: String,
        rule: String,
        category: ShieldCategory,
    },
    ElementPicked {
        tab_id: u64,
        selector: String,
    },
    OpenNewTab { url: String },
    MediaState { tab_id: u64, playing: bool },
    MediaMeta {
        tab_id: u64,
        playing: bool,
        has_video: bool,
        muted: bool,
        current_time: f64,
        duration: f64,
        title: String,
        artist: String,
    },
    FullscreenChanged { tab_id: u64, fullscreen: bool },
    ContextMenu {
        tab_id: u64,
        x: i32,
        y: i32,
        link_url: String,
        src_url: String,
        selection_text: String,
        is_editable: bool,
        page_url: String,
    },
    DownloadUpdated {
        id: u32,
        url: String,
        suggested_name: String,
        full_path: String,
        received_bytes: u64,
        total_bytes: u64,
        is_complete: bool,
        is_canceled: bool,
    },
    BrowserClosed { tab_id: u64 },
}

/// Shared CPU RGBA8 framebuffer painted by `CefRenderHandler::on_paint`.
#[derive(Default)]
pub struct CefFrameBuffer {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    pub generation: u64,
    pub dirty_box: Option<(u32, u32, u32, u32)>,
    pub full_dirty: bool,
    pub popup_shown: bool,
    pub popup_rect: (i32, i32, i32, i32),
    pub popup_width: u32,
    pub popup_height: u32,
    pub popup_rgba: Vec<u8>,
}

impl CefFrameBuffer {
    fn mark_dirty(&mut self, x: u32, y: u32, w: u32, h: u32) {
        if w == 0 || h == 0 || self.full_dirty {
            return;
        }
        let x2 = x.saturating_add(w).min(self.width);
        let y2 = y.saturating_add(h).min(self.height);
        if x >= x2 || y >= y2 {
            return;
        }
        self.dirty_box = Some(match self.dirty_box {
            Some((ox, oy, ow, oh)) => {
                let nx1 = ox.min(x);
                let ny1 = oy.min(y);
                let nx2 = ox.saturating_add(ow).max(x2).min(self.width);
                let ny2 = oy.saturating_add(oh).max(y2).min(self.height);
                (nx1, ny1, nx2.saturating_sub(nx1), ny2.saturating_sub(ny1))
            }
            None => (x, y, x2 - x, y2 - y),
        });
    }
    fn composite_popup(&mut self) {
        if !self.popup_shown
            || self.popup_width == 0
            || self.popup_height == 0
            || self.width == 0
            || self.height == 0
        {
            return;
        }
        let (px, py, _, _) = self.popup_rect;
        let vw = self.width as i32;
        let vh = self.height as i32;
        for row in 0..self.popup_height as i32 {
            let dy = py + row;
            if dy < 0 || dy >= vh {
                continue;
            }
            for col in 0..self.popup_width as i32 {
                let dx = px + col;
                if dx < 0 || dx >= vw {
                    continue;
                }
                let src_idx = ((row as u32 * self.popup_width + col as u32) * 4) as usize;
                let dst_idx = ((dy as u32 * self.width + dx as u32) * 4) as usize;
                if src_idx + 4 <= self.popup_rgba.len() && dst_idx + 4 <= self.rgba.len() {
                    let a = self.popup_rgba[src_idx + 3] as u32;
                    if a == 255 {
                        self.rgba[dst_idx..dst_idx + 4]
                            .copy_from_slice(&self.popup_rgba[src_idx..src_idx + 4]);
                    } else if a > 0 {
                        let inv = 255 - a;
                        for c in 0..3 {
                            self.rgba[dst_idx + c] = ((self.popup_rgba[src_idx + c] as u32 * a
                                + self.rgba[dst_idx + c] as u32 * inv)
                                / 255) as u8;
                        }
                        self.rgba[dst_idx + 3] = 255;
                    }
                }
            }
        }
    }
}

/// Fast word-level BGRA8 → RGBA8 pixel swizzle (little-endian: `[B, G, R, A]` -> `[R, G, B, A]`).
#[inline]
fn bgra_u32_to_rgba_u32(px: u32) -> u32 {
    (px & 0xFF00_FF00) | ((px & 0x00FF_0000) >> 16) | ((px & 0x0000_00FF) << 16)
}

/// Converts a CEF BGRA8 pixel buffer into tightly packed RGBA8.
#[inline]
fn copy_bgra_to_rgba(src: &[u8], dst: &mut Vec<u8>) {
    let n = src.len() & !3;
    dst.resize(n, 255);
    for (s, d) in src[..n].chunks_exact(4).zip(dst[..n].chunks_exact_mut(4)) {
        let px = u32::from_ne_bytes([s[0], s[1], s[2], s[3]]);
        d.copy_from_slice(&bgra_u32_to_rgba_u32(px).to_ne_bytes());
    }
}

/// Converts ONLY the dirty sub-rectangle `(rx, ry, rw, rh)` from a full BGRA8 buffer
/// directly into the matching rows of an existing full RGBA8 framebuffer.
fn copy_bgra_subrect_to_rgba(
    src: &[u8],
    full_w: u32,
    rx: u32,
    ry: u32,
    rw: u32,
    rh: u32,
    dst_full: &mut [u8],
) {
    let stride = (full_w as usize) * 4;
    let row_bytes = (rw as usize) * 4;
    let x_off = (rx as usize) * 4;
    for row in 0..rh as usize {
        let base = (ry as usize + row) * stride + x_off;
        if base + row_bytes > src.len() || base + row_bytes > dst_full.len() {
            break;
        }
        let s_row = &src[base..base + row_bytes];
        let d_row = &mut dst_full[base..base + row_bytes];
        for (s, d) in s_row.chunks_exact(4).zip(d_row.chunks_exact_mut(4)) {
            let px = u32::from_ne_bytes([s[0], s[1], s[2], s[3]]);
            d.copy_from_slice(&bgra_u32_to_rgba_u32(px).to_ne_bytes());
        }
    }
}

/// Computes the clamped union bounding box of CEF dirty rectangles.
fn union_dirty_rects(rects: &[Rect], max_w: u32, max_h: u32) -> Option<(u32, u32, u32, u32)> {
    let mut x1 = u32::MAX;
    let mut y1 = u32::MAX;
    let mut x2 = 0u32;
    let mut y2 = 0u32;
    for r in rects {
        if r.width <= 0 || r.height <= 0 {
            continue;
        }
        let rx1 = r.x.max(0) as u32;
        let ry1 = r.y.max(0) as u32;
        let rx2 = (r.x.saturating_add(r.width)).max(0) as u32;
        let ry2 = (r.y.saturating_add(r.height)).max(0) as u32;
        x1 = x1.min(rx1.min(max_w));
        y1 = y1.min(ry1.min(max_h));
        x2 = x2.max(rx2.min(max_w));
        y2 = y2.max(ry2.min(max_h));
    }
    if x1 < x2 && y1 < y2 {
        Some((x1, y1, x2 - x1, y2 - y1))
    } else {
        None
    }
}

/// `Send`-safe wrapper around a CEF `Browser` ref-counted pointer.
/// All calls on it are dispatched cleanly onto CEF's `ThreadId::UI` thread.
#[derive(Clone)]
struct SendBrowser(Browser);
unsafe impl Send for SendBrowser {}
unsafe impl Sync for SendBrowser {}

#[derive(Clone)]
struct SendRequestContext(RequestContext);
unsafe impl Send for SendRequestContext {}
unsafe impl Sync for SendRequestContext {}

#[derive(Clone)]
struct SharedViewport {
    logical_w: u32,
    logical_h: u32,
    ppp: f32,
}

impl Default for SharedViewport {
    fn default() -> Self {
        Self {
            logical_w: 1024,
            logical_h: 640,
            ppp: 1.0,
        }
    }
}

#[derive(Clone)]
struct SharedTabState {
    tab_id: u64,
    is_private: bool,
    viewport: Arc<Mutex<SharedViewport>>,
    frame: Arc<Mutex<CefFrameBuffer>>,
    browser: Arc<Mutex<Option<SendBrowser>>>,
    page_url: Arc<Mutex<String>>,
    events_tx: Sender<CefEvent>,
    repaint_cb: Arc<dyn Fn() + Send + Sync>,
    shield: Arc<RwLock<VaneShieldEngine>>,
    veil_cfg: Arc<RwLock<VeilNetworkConfig>>,
    block_popups: Arc<AtomicBool>,
    dsp_cfg: Arc<RwLock<VaneAudioDspConfig>>,
    dsp_out: Arc<Mutex<Option<VaneAudioDspOutput>>>,
    spectrum: Arc<Mutex<Option<Arc<AudioSpectrumCapture>>>>,
    closed: Arc<AtomicBool>,
}

// ---------- CEF Task Helper ----------

wrap_task! {
    struct ClosureTask {
        f: Arc<Mutex<Option<Box<dyn FnOnce() + Send + 'static>>>>,
    }

    impl Task {
        fn execute(&self) {
            if let Ok(mut guard) = self.f.lock() {
                if let Some(func) = guard.take() {
                    func();
                }
            }
        }
    }
}

fn run_on_cef_ui<F: FnOnce() + Send + 'static>(f: F) {
    let mut task = ClosureTask::new(Arc::new(Mutex::new(Some(Box::new(f)))));
    let _ = post_task(ThreadId::UI, Some(&mut task));
}

// ---------- CEF App & BrowserProcessHandler ----------

wrap_browser_process_handler! {
    struct VaneBrowserProcessHandler;
    impl BrowserProcessHandler {}
}

wrap_app! {
    struct VaneCefApp {
        doh_url: String,
        extension_dirs_csv: String,
    }

    impl App {
        fn on_before_command_line_processing(
            &self,
            process_type: Option<&CefString>,
            command_line: Option<&mut CommandLine>,
        ) {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                // Only configure global switches in the browser process (empty process_type).
                let is_browser = process_type.is_none_or(|p| p.to_string().is_empty());
                if !is_browser {
                    return;
                }
                let Some(cmd) = command_line else {
                    return;
                };
                let switches = [
                    "disable-background-networking",
                    "disable-client-side-phishing-detection",
                    "disable-component-update",
                    "disable-domain-reliability",
                    "metrics-recording-only",
                    "no-pings",
                    "enable-smooth-scrolling",
                    "enable-gpu-rasterization",
                    "enable-zero-copy",
                    "enable-accelerated-video-decode",
                    "enable-accelerated-mjpeg-decode",
                    "ignore-gpu-blocklist",
                    "disable-gpu-vsync",
                ];
                for sw in switches {
                    cmd.append_switch(Some(&CefString::from(sw)));
                }
                cmd.append_switch_with_value(
                    Some(&CefString::from("use-angle")),
                    Some(&CefString::from("d3d11")),
                );
                cmd.append_switch_with_value(
                    Some(&CefString::from("enable-features")),
                    Some(&CefString::from("CanvasOopRasterization,PlatformHEVCDecoderSupport,DirectCompositionVideoOverlays,MediaFoundationD3D11VideoCapture")),
                );
                cmd.append_switch_with_value(
                    Some(&CefString::from("autoplay-policy")),
                    Some(&CefString::from("no-user-gesture-required")),
                );
                // Preserves Vane's `AUDIO_SVC=0` invariant and keeps audio decoding in-process.
                cmd.append_switch_with_value(
                    Some(&CefString::from("disable-features")),
                    Some(&CefString::from("AudioServiceOutOfProcess,AudioServiceSandbox")),
                );
                if !self.doh_url.is_empty() {
                    cmd.append_switch_with_value(
                        Some(&CefString::from("dns-over-https-mode")),
                        Some(&CefString::from("automatic")),
                    );
                    cmd.append_switch_with_value(
                        Some(&CefString::from("dns-over-https-templates")),
                        Some(&CefString::from(self.doh_url.as_str())),
                    );
                }
                if !self.extension_dirs_csv.is_empty() {
                    cmd.append_switch_with_value(
                        Some(&CefString::from("load-extension")),
                        Some(&CefString::from(self.extension_dirs_csv.as_str())),
                    );
                }
            }));
        }

        fn browser_process_handler(&self) -> Option<BrowserProcessHandler> {
            Some(VaneBrowserProcessHandler::new())
        }
    }
}

// ---------- Per-Tab CEF Handlers ----------

wrap_render_handler! {
    struct VaneRenderHandler {
        state: SharedTabState,
    }

    impl RenderHandler {
        fn view_rect(&self, _browser: Option<&mut Browser>, rect: Option<&mut Rect>) {
            if let Some(r) = rect {
                let vp = self.state.viewport.lock().map(|g| g.clone()).unwrap_or_default();
                r.x = 0;
                r.y = 0;
                r.width = vp.logical_w.max(64) as i32;
                r.height = vp.logical_h.max(64) as i32;
            }
        }

        fn screen_info(
            &self,
            _browser: Option<&mut Browser>,
            screen_info: Option<&mut ScreenInfo>,
        ) -> ::std::os::raw::c_int {
            if let Some(si) = screen_info {
                let vp = self.state.viewport.lock().map(|g| g.clone()).unwrap_or_default();
                let r = Rect {
                    x: 0,
                    y: 0,
                    width: vp.logical_w.max(64) as i32,
                    height: vp.logical_h.max(64) as i32,
                };
                si.size = std::mem::size_of::<cef::sys::_cef_screen_info_t>();
                si.device_scale_factor = vp.ppp.clamp(1.0, 4.0);
                si.depth = 24;
                si.depth_per_component = 8;
                si.is_monochrome = 0;
                si.rect = r.clone();
                si.available_rect = r;
                return 1;
            }
            0
        }

        fn on_popup_show(&self, _browser: Option<&mut Browser>, show: ::std::os::raw::c_int) {
            if let Ok(mut fb) = self.state.frame.lock() {
                fb.popup_shown = show != 0;
                fb.full_dirty = true;
                if show == 0 {
                    fb.popup_rgba.clear();
                    fb.popup_width = 0;
                    fb.popup_height = 0;
                }
                fb.generation = fb.generation.wrapping_add(1);
            }
            (self.state.repaint_cb)();
        }

        fn on_popup_size(&self, _browser: Option<&mut Browser>, rect: Option<&Rect>) {
            if let (Some(r), Ok(mut fb)) = (rect, self.state.frame.lock()) {
                fb.popup_rect = (r.x, r.y, r.width, r.height);
                fb.full_dirty = true;
            }
        }

        fn on_paint(
            &self,
            _browser: Option<&mut Browser>,
            type_: PaintElementType,
            dirty_rects: Option<&[Rect]>,
            buffer: *const u8,
            width: ::std::os::raw::c_int,
            height: ::std::os::raw::c_int,
        ) {
            if self.state.closed.load(Ordering::Acquire) {
                return;
            }
            let _ = catch_unwind(AssertUnwindSafe(|| {
                if buffer.is_null() || width <= 0 || height <= 0 {
                    return;
                }
                let w = width as u32;
                let h = height as u32;
                let len = (w as usize).saturating_mul(h as usize).saturating_mul(4);
                let src = unsafe { std::slice::from_raw_parts(buffer, len) };
                if let Ok(mut fb) = self.state.frame.lock() {
                    if type_ == PaintElementType::VIEW {
                        let same_size = fb.width == w && fb.height == h && fb.rgba.len() == len;
                        let partial_box = if same_size && !fb.popup_shown && !fb.full_dirty {
                            dirty_rects
                                .and_then(|rs| union_dirty_rects(rs, w, h))
                                .filter(|&(_, _, dw, dh)| {
                                    (dw as u64) * (dh as u64) * 100 <= (w as u64) * (h as u64) * 55
                                })
                        } else {
                            None
                        };
                        if let Some((rx, ry, rw, rh)) = partial_box {
                            copy_bgra_subrect_to_rgba(src, w, rx, ry, rw, rh, &mut fb.rgba);
                            fb.mark_dirty(rx, ry, rw, rh);
                        } else {
                            fb.width = w;
                            fb.height = h;
                            copy_bgra_to_rgba(src, &mut fb.rgba);
                            fb.composite_popup();
                            fb.full_dirty = true;
                            fb.dirty_box = None;
                        }
                    } else if type_ == PaintElementType::POPUP {
                        fb.popup_width = w;
                        fb.popup_height = h;
                        copy_bgra_to_rgba(src, &mut fb.popup_rgba);
                        fb.composite_popup();
                        fb.full_dirty = true;
                        fb.dirty_box = None;
                    }
                    fb.generation = fb.generation.wrapping_add(1);
                }
                (self.state.repaint_cb)();
            }));
        }
    }
}

wrap_resource_request_handler! {
    struct VaneResourceRequestHandler {
        state: SharedTabState,
    }

    impl ResourceRequestHandler {
        fn on_before_resource_load(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            request: Option<&mut Request>,
            _callback: Option<&mut Callback>,
        ) -> ReturnValue {
            if self.state.closed.load(Ordering::Acquire) {
                return ReturnValue::CANCEL;
            }
            let is_main = frame.is_some_and(|f| f.is_main() != 0);
            catch_unwind(AssertUnwindSafe(|| {
                let Some(req) = request else {
                    return ReturnValue::CONTINUE;
                };
                let req_url = CefString::from(&req.url()).to_string();
                if req_url.is_empty()
                    || req_url.starts_with("data:")
                    || req_url.starts_with("blob:")
                    || req_url.starts_with("chrome-extension:")
                    || req_url.starts_with("chrome-devtools:")
                    || req_url.starts_with("devtools:")
                {
                    return ReturnValue::CONTINUE;
                }
                let page_url = self
                    .state
                    .page_url
                    .lock()
                    .map(|g| g.clone())
                    .unwrap_or_default();
                let site_host = extract_host(&page_url)
                    .or_else(|| extract_host(&req_url))
                    .unwrap_or_default();

                // 1) First-party VaneShield pre-socket ad/tracker/popup blocking
                if let Ok(shield) = self.state.shield.read() {
                    if let Some(decision) = shield.evaluate_request(&req_url, &page_url) {
                        let _ = self.state.events_tx.send(CefEvent::Blocked {
                            tab_id: self.state.tab_id,
                            site_host,
                            url: req_url.clone(),
                            host: decision.matched_host,
                            rule: decision.rule,
                            category: decision.category,
                        });
                        return ReturnValue::CANCEL;
                    }
                    if is_main {
                        if let Some(stripped) = shield.strip_tracking_params(&req_url, &page_url) {
                            req.set_url(Some(&CefString::from(stripped.as_str())));
                        }
                    }
                }

                // 2) Veil-ONLY (private mode ONLY) virtual region headers & Google Global NCR rewrite
                if self.state.is_private {
                    let veil_region = self
                        .state
                        .veil_cfg
                        .read()
                        .map(|c| c.region)
                        .unwrap_or(VeilRegion::Off);
                    if veil_region != VeilRegion::Off {
                        req.set_header_by_name(
                            Some(&CefString::from("Accept-Language")),
                            Some(&CefString::from(veil_region.accept_language())),
                            1,
                        );
                        if is_main {
                            if let Some(rewritten) =
                                rewrite_google_url_for_veil(&req_url, veil_region)
                            {
                                req.set_url(Some(&CefString::from(rewritten.as_str())));
                                req.set_header_by_name(
                                    Some(&CefString::from("Referer")),
                                    Some(&CefString::from("")),
                                    1,
                                );
                            }
                        }
                    }
                }

                ReturnValue::CONTINUE
            }))
            .unwrap_or(ReturnValue::CONTINUE)
        }
    }
}

wrap_request_handler! {
    struct VaneRequestHandler {
        state: SharedTabState,
    }

    impl RequestHandler {
        fn resource_request_handler(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _request: Option<&mut Request>,
            _is_navigation: ::std::os::raw::c_int,
            _is_download: ::std::os::raw::c_int,
            _request_initiator: Option<&CefString>,
            _disable_default_handling: Option<&mut ::std::os::raw::c_int>,
        ) -> Option<ResourceRequestHandler> {
            Some(VaneResourceRequestHandler::new(self.state.clone()))
        }
    }
}

wrap_audio_handler! {
    struct VaneAudioHandler {
        state: SharedTabState,
        processor: Arc<Mutex<VaneAudioDspProcessor>>,
        sample_rate: Arc<Mutex<u32>>,
        channels: Arc<Mutex<usize>>,
        scratch: Arc<Mutex<Vec<f32>>>,
    }

    impl AudioHandler {
        fn audio_parameters(
            &self,
            _browser: Option<&mut Browser>,
            params: Option<&mut AudioParameters>,
        ) -> ::std::os::raw::c_int {
            let flat = self
                .state
                .dsp_cfg
                .read()
                .map(|c| c.is_effectively_flat())
                .unwrap_or(true);
            let out_sr = self
                .state
                .dsp_out
                .lock()
                .ok()
                .and_then(|g| g.as_ref().filter(|o| o.is_active()).map(|o| o.sample_rate()));
            // Safety invariant: only intercept PCM when DSP is actively shaping audio AND WASAPI is open.
            if flat || out_sr.is_none() {
                return 0;
            }
            if let (Some(p), Some(sr)) = (params, out_sr) {
                p.channel_layout = ChannelLayout::LAYOUT_STEREO;
                p.sample_rate = sr as i32;
                p.frames_per_buffer = 512;
                if let Ok(mut g) = self.sample_rate.lock() {
                    *g = sr;
                }
                if let Ok(mut pr) = self.processor.lock() {
                    *pr = VaneAudioDspProcessor::new(sr as f32);
                }
                return 1;
            }
            0
        }

        fn on_audio_stream_started(
            &self,
            _browser: Option<&mut Browser>,
            params: Option<&AudioParameters>,
            channels: ::std::os::raw::c_int,
        ) {
            if let Some(p) = params {
                if let Ok(mut sr) = self.sample_rate.lock() {
                    *sr = p.sample_rate.max(8_000) as u32;
                }
            }
            if let Ok(mut ch) = self.channels.lock() {
                *ch = channels.max(1) as usize;
            }
            let _ = self.state.events_tx.send(CefEvent::MediaState {
                tab_id: self.state.tab_id,
                playing: true,
            });
        }

        fn on_audio_stream_packet(
            &self,
            _browser: Option<&mut Browser>,
            data: *mut *const f32,
            frames: ::std::os::raw::c_int,
            _pts: i64,
        ) {
            if self.state.closed.load(Ordering::Acquire) {
                return;
            }
            let _ = catch_unwind(AssertUnwindSafe(|| {
                if data.is_null() || frames <= 0 || frames > 65_536 {
                    return;
                }
                let n_frames = frames as usize;
                let ch_count = self.channels.lock().map(|g| *g).unwrap_or(2).clamp(1, 16);
                let sr = self.sample_rate.lock().map(|g| *g).unwrap_or(48_000) as f32;
                let mut scratch = match self.scratch.lock() {
                    Ok(g) => g,
                    Err(_) => return,
                };
                scratch.clear();
                scratch.reserve(n_frames * 2);
                unsafe {
                    let p_l = *data;
                    let p_r = if ch_count >= 2 { *data.add(1) } else { p_l };
                    if p_l.is_null() {
                        return;
                    }
                    let l_slice = std::slice::from_raw_parts(p_l, n_frames);
                    let r_slice = if !p_r.is_null() {
                        std::slice::from_raw_parts(p_r, n_frames)
                    } else {
                        l_slice
                    };
                    for i in 0..n_frames {
                        scratch.push(l_slice[i]);
                        scratch.push(r_slice[i]);
                    }
                }
                if let Ok(cfg) = self.state.dsp_cfg.read() {
                    if let Ok(mut pr) = self.processor.lock() {
                        pr.process_stereo_in_place(&mut scratch, &cfg);
                    }
                }
                if let Ok(spec) = self.state.spectrum.lock() {
                    if let Some(cap) = spec.as_ref() {
                        cap.push_external_pcm(&scratch, sr);
                    }
                }
                if let Ok(out) = self.state.dsp_out.lock() {
                    if let Some(o) = out.as_ref() {
                        o.push_stereo(&scratch);
                    }
                }
            }));
        }

        fn on_audio_stream_stopped(&self, _browser: Option<&mut Browser>) {
            let _ = self.state.events_tx.send(CefEvent::MediaState {
                tab_id: self.state.tab_id,
                playing: false,
            });
        }
    }
}

wrap_display_handler! {
    struct VaneDisplayHandler {
        state: SharedTabState,
    }

    impl DisplayHandler {
        fn on_address_change(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            url: Option<&CefString>,
        ) {
            if frame.is_some_and(|f| f.is_main() == 0) {
                return;
            }
            if let Some(u) = url {
                let s = u.to_string();
                if let Ok(mut g) = self.state.page_url.lock() {
                    *g = s.clone();
                }
                let _ = self.state.events_tx.send(CefEvent::UrlChanged {
                    tab_id: self.state.tab_id,
                    url: s,
                });
                (self.state.repaint_cb)();
            }
        }

        fn on_title_change(&self, _browser: Option<&mut Browser>, title: Option<&CefString>) {
            if let Some(t) = title {
                let s = t.to_string();
                if !s.is_empty() {
                    let _ = self.state.events_tx.send(CefEvent::TitleChanged {
                        tab_id: self.state.tab_id,
                        title: s,
                    });
                    (self.state.repaint_cb)();
                }
            }
        }

        fn on_fullscreen_mode_change(
            &self,
            _browser: Option<&mut Browser>,
            fullscreen: ::std::os::raw::c_int,
        ) {
            let _ = self.state.events_tx.send(CefEvent::FullscreenChanged {
                tab_id: self.state.tab_id,
                fullscreen: fullscreen != 0,
            });
            (self.state.repaint_cb)();
        }

        fn on_favicon_urlchange(
            &self,
            _browser: Option<&mut Browser>,
            icon_urls: Option<&mut CefStringList>,
        ) {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                let mut urls = Vec::new();
                if let Some(list) = icon_urls {
                    let raw: *mut cef::sys::_cef_string_list_t = list.into();
                    if !raw.is_null() {
                        let count = unsafe { cef::sys::cef_string_list_size(raw) };
                        for i in 0..count {
                            let mut item = unsafe { std::mem::zeroed() };
                            if unsafe { cef::sys::cef_string_list_value(raw, i, &mut item) } != 0 {
                                let s = CefString::from(&item as *const _).to_string();
                                unsafe {
                                    cef::sys::cef_string_utf16_clear(&mut item);
                                }
                                if !s.is_empty() {
                                    urls.push(s);
                                }
                            }
                        }
                    }
                }
                if !urls.is_empty() {
                    let _ = self.state.events_tx.send(CefEvent::FaviconChanged {
                        tab_id: self.state.tab_id,
                        urls,
                    });
                }
            }));
        }

        fn on_cursor_change(
            &self,
            _browser: Option<&mut Browser>,
            _cursor: cef::sys::HCURSOR,
            type_: CursorType,
            _custom_cursor_info: Option<&CursorInfo>,
        ) -> ::std::os::raw::c_int {
            let _ = self.state.events_tx.send(CefEvent::CursorChanged {
                tab_id: self.state.tab_id,
                cursor: CefCursorKind::from(type_),
            });
            0
        }

        fn on_loading_progress_change(&self, _browser: Option<&mut Browser>, progress: f64) {
            let _ = self.state.events_tx.send(CefEvent::LoadProgress {
                tab_id: self.state.tab_id,
                progress: progress.clamp(0.0, 1.0) as f32,
            });
            (self.state.repaint_cb)();
        }

        fn on_console_message(
            &self,
            _browser: Option<&mut Browser>,
            level: LogSeverity,
            message: Option<&CefString>,
            source: Option<&CefString>,
            line: ::std::os::raw::c_int,
        ) -> ::std::os::raw::c_int {
            catch_unwind(AssertUnwindSafe(|| {
                let msg = message.map(|m| m.to_string()).unwrap_or_default();
                if let Some(sel) = msg.strip_prefix("__VANE_PICK__:") {
                    let cleaned = sel.trim().to_string();
                    if !cleaned.is_empty() {
                        let _ = self.state.events_tx.send(CefEvent::ElementPicked {
                            tab_id: self.state.tab_id,
                            selector: cleaned,
                        });
                        (self.state.repaint_cb)();
                    }
                    return 1;
                }
                if let Some(rule) = msg.strip_prefix("__VANE_SHIELD_YT__:") {
                    let cleaned = rule.trim().to_string();
                    if !cleaned.is_empty() {
                        let page_url = self
                            .state
                            .page_url
                            .lock()
                            .map(|g| g.clone())
                            .unwrap_or_default();
                        let _ = self.state.events_tx.send(CefEvent::Blocked {
                            tab_id: self.state.tab_id,
                            site_host: "youtube.com".to_string(),
                            url: page_url,
                            host: "youtube.com".to_string(),
                            rule: cleaned,
                            category: ShieldCategory::Ads,
                        });
                        (self.state.repaint_cb)();
                    }
                    return 1;
                }
                if let Some(json_str) = msg.strip_prefix("__VANE_MEDIA__:") {
                    if let Ok(v) = serde_json::from_str::<serde_json::Value>(json_str.trim()) {
                        let _ = self.state.events_tx.send(CefEvent::MediaMeta {
                            tab_id: self.state.tab_id,
                            playing: v.get("playing").and_then(|x| x.as_bool()).unwrap_or(false),
                            has_video: v.get("has_video").and_then(|x| x.as_bool()).unwrap_or(false),
                            muted: v.get("muted").and_then(|x| x.as_bool()).unwrap_or(false),
                            current_time: v
                                .get("current_time")
                                .and_then(|x| x.as_f64())
                                .unwrap_or(0.0),
                            duration: v.get("duration").and_then(|x| x.as_f64()).unwrap_or(0.0),
                            title: v
                                .get("title")
                                .and_then(|x| x.as_str())
                                .unwrap_or("")
                                .to_string(),
                            artist: v
                                .get("artist")
                                .and_then(|x| x.as_str())
                                .unwrap_or("")
                                .to_string(),
                        });
                        (self.state.repaint_cb)();
                    }
                    return 1;
                }
                let lvl = if level == LogSeverity::WARNING {
                    "warn"
                } else if level == LogSeverity::ERROR {
                    "error"
                } else {
                    "log"
                };
                let _ = self.state.events_tx.send(CefEvent::ConsoleMessage {
                    tab_id: self.state.tab_id,
                    level: lvl.to_string(),
                    message: msg,
                    source: source.map(|s| s.to_string()).unwrap_or_default(),
                    line,
                });
                0
            }))
            .unwrap_or(0)
        }
    }
}

wrap_load_handler! {
    struct VaneLoadHandler {
        state: SharedTabState,
    }

    impl LoadHandler {
        fn on_loading_state_change(
            &self,
            _browser: Option<&mut Browser>,
            is_loading: ::std::os::raw::c_int,
            can_go_back: ::std::os::raw::c_int,
            can_go_forward: ::std::os::raw::c_int,
        ) {
            let _ = self.state.events_tx.send(CefEvent::LoadingState {
                tab_id: self.state.tab_id,
                is_loading: is_loading != 0,
                can_go_back: can_go_back != 0,
                can_go_forward: can_go_forward != 0,
            });
            (self.state.repaint_cb)();
        }

        fn on_load_end(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _http_status_code: ::std::os::raw::c_int,
        ) {
            if self.state.closed.load(Ordering::Acquire) {
                return;
            }
            let _ = catch_unwind(AssertUnwindSafe(|| {
                let Some(f) = frame else {
                    return;
                };
                if f.is_main() == 0 {
                    return;
                }
                let page_url = self
                    .state
                    .page_url
                    .lock()
                    .map(|g| g.clone())
                    .unwrap_or_default();
                let site_host = extract_host(&page_url).unwrap_or_default();
                let empty = CefString::default();
                if let Ok(shield) = self.state.shield.read() {
                    if let Some(css) = shield.cosmetic_css_for_site(&site_host) {
                        let js = build_cosmetic_inject_js(&css);
                        f.execute_java_script(Some(&CefString::from(js.as_str())), Some(&empty), 0);
                    }
                    if let Some(yt_js) = shield.youtube_adblock_js(&site_host) {
                        f.execute_java_script(Some(&CefString::from(yt_js.as_str())), Some(&empty), 0);
                    }
                }
                f.execute_java_script(Some(&CefString::from(VANE_MEDIA_OBSERVER_JS)), Some(&empty), 0);
                if self.state.is_private {
                    let region = self
                        .state
                        .veil_cfg
                        .read()
                        .map(|c| c.region)
                        .unwrap_or(VeilRegion::Off);
                    if let Some(js) = build_veil_spoof_js(region) {
                        f.execute_java_script(Some(&CefString::from(js.as_str())), Some(&empty), 0);
                    }
                }
            }));
        }

        fn on_load_start(
            &self,
            _browser: Option<&mut Browser>,
            frame: Option<&mut Frame>,
            _transition_type: TransitionType,
        ) {
            if self.state.closed.load(Ordering::Acquire) {
                return;
            }
            let _ = catch_unwind(AssertUnwindSafe(|| {
                let Some(f) = frame else {
                    return;
                };
                if f.is_main() == 0 {
                    return;
                }
                let frame_url = CefString::from(&f.url()).to_string();
                let url_now = if !frame_url.is_empty() {
                    frame_url
                } else {
                    self.state
                        .page_url
                        .lock()
                        .map(|g| g.clone())
                        .unwrap_or_default()
                };
                let site_host = extract_host(&url_now).unwrap_or_default();
                let empty = CefString::default();
                if let Ok(shield) = self.state.shield.read() {
                    if let Some(css) = shield.cosmetic_css_for_site(&site_host) {
                        let js = build_cosmetic_inject_js(&css);
                        f.execute_java_script(Some(&CefString::from(js.as_str())), Some(&empty), 0);
                    }
                    if let Some(yt_js) = shield.youtube_adblock_js(&site_host) {
                        f.execute_java_script(Some(&CefString::from(yt_js.as_str())), Some(&empty), 0);
                    }
                }
                if self.state.is_private {
                    let region = self
                        .state
                        .veil_cfg
                        .read()
                        .map(|c| c.region)
                        .unwrap_or(VeilRegion::Off);
                    if let Some(js) = build_veil_spoof_js(region) {
                        f.execute_java_script(Some(&CefString::from(js.as_str())), Some(&empty), 0);
                    }
                }
            }));
        }
    }
}

wrap_life_span_handler! {
    struct VaneLifeSpanHandler {
        state: SharedTabState,
    }

    impl LifeSpanHandler {
        fn on_before_popup(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            _popup_id: ::std::os::raw::c_int,
            target_url: Option<&CefString>,
            _target_frame_name: Option<&CefString>,
            _target_disposition: WindowOpenDisposition,
            user_gesture: ::std::os::raw::c_int,
            _popup_features: Option<&PopupFeatures>,
            _window_info: Option<&mut WindowInfo>,
            _client: Option<&mut Option<Client>>,
            _settings: Option<&mut BrowserSettings>,
            _extra_info: Option<&mut Option<DictionaryValue>>,
            _no_javascript_access: Option<&mut ::std::os::raw::c_int>,
        ) -> ::std::os::raw::c_int {
            catch_unwind(AssertUnwindSafe(|| {
                let url = target_url.map(|u| u.to_string()).unwrap_or_default();
                let page_url = self
                    .state
                    .page_url
                    .lock()
                    .map(|g| g.clone())
                    .unwrap_or_default();
                let site_host = extract_host(&page_url).unwrap_or_default();
                let block_popups = self.state.block_popups.load(Ordering::Relaxed);
                if block_popups {
                    if let Ok(shield) = self.state.shield.read() {
                        if let Some(decision) = shield.evaluate_popup(&url, &page_url) {
                            let _ = self.state.events_tx.send(CefEvent::Blocked {
                                tab_id: self.state.tab_id,
                                site_host,
                                url,
                                host: decision.matched_host,
                                rule: decision.rule,
                                category: decision.category,
                            });
                            return 1;
                        }
                    }
                }
                if user_gesture == 0 && block_popups {
                    let _ = self.state.events_tx.send(CefEvent::Blocked {
                        tab_id: self.state.tab_id,
                        site_host,
                        url,
                        host: "popup".to_string(),
                        rule: "ad-popup-blocked".to_string(),
                        category: ShieldCategory::Popups,
                    });
                    return 1;
                }
                if !url.is_empty() && !url.starts_with("about:blank") {
                    let _ = self.state.events_tx.send(CefEvent::OpenNewTab { url });
                    (self.state.repaint_cb)();
                }
                1 // Always route popups into Vane tabs instead of spawning orphan OS windows.
            }))
            .unwrap_or(1)
        }

        fn on_after_created(&self, browser: Option<&mut Browser>) {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                if let Some(b) = browser {
                    if let Ok(mut slot) = self.state.browser.lock() {
                        *slot = Some(SendBrowser(b.clone()));
                    }
                    let b_arc = Arc::clone(&self.state.browser);
                    run_on_cef_ui(move || {
                        if let Ok(g) = b_arc.lock() {
                            if let Some(ref sb) = *g {
                                if let Some(h) = sb.0.host() {
                                    h.notify_screen_info_changed();
                                    h.was_resized();
                                    h.invalidate(PaintElementType::VIEW);
                                }
                            }
                        }
                    });
                }
            }));
        }

        fn on_before_close(&self, _browser: Option<&mut Browser>) {
            if let Ok(mut slot) = self.state.browser.lock() {
                *slot = None;
            }
            self.state.closed.store(true, Ordering::Release);
            let _ = self.state.events_tx.send(CefEvent::BrowserClosed {
                tab_id: self.state.tab_id,
            });
        }
    }
}

wrap_context_menu_handler! {
    struct VaneContextMenuHandler {
        state: SharedTabState,
    }

    impl ContextMenuHandler {
        fn on_before_context_menu(
            &self,
            _browser: Option<&mut Browser>,
            _frame: Option<&mut Frame>,
            params: Option<&mut ContextMenuParams>,
            model: Option<&mut MenuModel>,
        ) {
            let _ = catch_unwind(AssertUnwindSafe(|| {
                if let Some(m) = model {
                    m.clear();
                }
                if let Some(p) = params {
                    let _ = self.state.events_tx.send(CefEvent::ContextMenu {
                        tab_id: self.state.tab_id,
                        x: p.xcoord(),
                        y: p.ycoord(),
                        link_url: CefString::from(&p.link_url()).to_string(),
                        src_url: CefString::from(&p.source_url()).to_string(),
                        selection_text: CefString::from(&p.selection_text()).to_string(),
                        is_editable: p.is_editable() != 0,
                        page_url: CefString::from(&p.page_url()).to_string(),
                    });
                    (self.state.repaint_cb)();
                }
            }));
        }
    }
}

wrap_download_handler! {
    struct VaneDownloadHandler {
        state: SharedTabState,
    }

    impl DownloadHandler {
        fn on_before_download(
            &self,
            _browser: Option<&mut Browser>,
            download_item: Option<&mut DownloadItem>,
            suggested_name: Option<&CefString>,
            callback: Option<&mut BeforeDownloadCallback>,
        ) -> ::std::os::raw::c_int {
            if let (Some(item), Some(cb)) = (download_item, callback) {
                let name = suggested_name.map(|n| n.to_string()).unwrap_or_else(|| {
                    CefString::from(&item.suggested_file_name()).to_string()
                });
                let dl_dir = std::env::var("USERPROFILE")
                    .map(|p| PathBuf::from(p).join("Downloads"))
                    .unwrap_or_else(|_| PathBuf::from("."));
                let target = dl_dir.join(&name);
                cb.cont(Some(&CefString::from(target.to_string_lossy().as_ref())), 0);
                let _ = self.state.events_tx.send(CefEvent::DownloadUpdated {
                    id: item.id(),
                    url: CefString::from(&item.url()).to_string(),
                    suggested_name: name,
                    full_path: target.to_string_lossy().to_string(),
                    received_bytes: item.received_bytes().max(0) as u64,
                    total_bytes: item.total_bytes().max(0) as u64,
                    is_complete: false,
                    is_canceled: false,
                });
                return 1;
            }
            0
        }

        fn on_download_updated(
            &self,
            _browser: Option<&mut Browser>,
            download_item: Option<&mut DownloadItem>,
            _callback: Option<&mut DownloadItemCallback>,
        ) {
            if let Some(item) = download_item {
                let _ = self.state.events_tx.send(CefEvent::DownloadUpdated {
                    id: item.id(),
                    url: CefString::from(&item.url()).to_string(),
                    suggested_name: CefString::from(&item.suggested_file_name()).to_string(),
                    full_path: CefString::from(&item.full_path()).to_string(),
                    received_bytes: item.received_bytes().max(0) as u64,
                    total_bytes: item.total_bytes().max(0) as u64,
                    is_complete: item.is_complete() != 0,
                    is_canceled: item.is_canceled() != 0,
                });
                (self.state.repaint_cb)();
            }
        }
    }
}

wrap_client! {
    struct VaneCefClient {
        state: SharedTabState,
        audio_processor: Arc<Mutex<VaneAudioDspProcessor>>,
        audio_sr: Arc<Mutex<u32>>,
        audio_ch: Arc<Mutex<usize>>,
        audio_scratch: Arc<Mutex<Vec<f32>>>,
    }

    impl Client {
        fn render_handler(&self) -> Option<RenderHandler> {
            Some(VaneRenderHandler::new(self.state.clone()))
        }
        fn request_handler(&self) -> Option<RequestHandler> {
            Some(VaneRequestHandler::new(self.state.clone()))
        }
        fn audio_handler(&self) -> Option<AudioHandler> {
            Some(VaneAudioHandler::new(
                self.state.clone(),
                Arc::clone(&self.audio_processor),
                Arc::clone(&self.audio_sr),
                Arc::clone(&self.audio_ch),
                Arc::clone(&self.audio_scratch),
            ))
        }
        fn display_handler(&self) -> Option<DisplayHandler> {
            Some(VaneDisplayHandler::new(self.state.clone()))
        }
        fn load_handler(&self) -> Option<LoadHandler> {
            Some(VaneLoadHandler::new(self.state.clone()))
        }
        fn life_span_handler(&self) -> Option<LifeSpanHandler> {
            Some(VaneLifeSpanHandler::new(self.state.clone()))
        }
        fn context_menu_handler(&self) -> Option<ContextMenuHandler> {
            Some(VaneContextMenuHandler::new(self.state.clone()))
        }
        fn download_handler(&self) -> Option<DownloadHandler> {
            Some(VaneDownloadHandler::new(self.state.clone()))
        }
    }
}

// ---------- Global CEF Runtime Guard ----------

static CEF_INITIALIZED: OnceLock<Result<PathBuf, String>> = OnceLock::new();
static CEF_SHUTDOWN_DONE: AtomicBool = AtomicBool::new(false);

fn doh_template_for(provider: DnsProvider) -> String {
    match provider {
        DnsProvider::Cloudflare => "https://cloudflare-dns.com/dns-query".to_string(),
        DnsProvider::Quad9 => "https://dns.quad9.net/dns-query".to_string(),
        DnsProvider::Google => "https://dns.google/dns-query".to_string(),
        DnsProvider::System => String::new(),
    }
}

fn find_worker_exe() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    for name in ["vEngineWorker.exe", "vane-worker.exe"] {
        let cand = dir.join(name);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn init_cef_once(
    data_dir: &Path,
    dns: DnsProvider,
    extension_dirs: &[PathBuf],
) -> Result<PathBuf, String> {
    CEF_INITIALIZED
        .get_or_init(|| {
            let cef_dir = prepare_cef_dll_directory().ok_or_else(|| {
                "CEF 158 runtime (libcef.dll) not found in runtime/cef/ or CEF_PATH".to_string()
            })?;
            let _ = api_hash(cef::sys::CEF_API_VERSION_LAST, 0);

            let worker_path = find_worker_exe().unwrap_or_else(|| {
                std::env::current_exe().unwrap_or_else(|_| PathBuf::from("vEngineWorker.exe"))
            });
            let cache_root = data_dir.join("cef_profile");
            let _ = std::fs::create_dir_all(&cache_root);
            let locales_dir = cef_dir.join("locales");

            let valid_exts = collect_valid_extension_dirs(extension_dirs);
            let ext_csv = valid_exts
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(",");

            let settings = Settings {
                size: std::mem::size_of::<cef::sys::_cef_settings_t>(),
                no_sandbox: 1,
                browser_subprocess_path: CefString::from(worker_path.to_string_lossy().as_ref()),
                multi_threaded_message_loop: 1,
                windowless_rendering_enabled: 1,
                root_cache_path: CefString::from(cache_root.to_string_lossy().as_ref()),
                cache_path: CefString::from(cache_root.to_string_lossy().as_ref()),
                persist_session_cookies: 1,
                user_agent: CefString::from(VENGINE_USER_AGENT),
                resources_dir_path: CefString::from(cef_dir.to_string_lossy().as_ref()),
                locales_dir_path: CefString::from(locales_dir.to_string_lossy().as_ref()),
                log_severity: LogSeverity::DISABLE,
                background_color: 0xFFFF_FFFF,
                ..Default::default()
            };

            let mut app = VaneCefApp::new(doh_template_for(dns), ext_csv);
            let args = cef::args::Args::new();
            let ok = initialize(
                Some(args.as_main_args()),
                Some(&settings),
                Some(&mut app),
                std::ptr::null_mut(),
            );
            if ok == 0 {
                return Err("cef::initialize() returned 0".to_string());
            }
            Ok(cef_dir)
        })
        .clone()
}

fn apply_proxy_to_context(ctx: &RequestContext, proxy_url: &str) {
    let _ = catch_unwind(AssertUnwindSafe(|| {
        let proxy_key = CefString::from("proxy");
        if ctx.can_set_preference(Some(&proxy_key)) == 0 {
            return;
        }
        let trimmed = proxy_url.trim();
        let Some(dict) = dictionary_value_create() else {
            return;
        };
        if trimmed.is_empty() {
            let _ = dict.set_string(Some(&CefString::from("mode")), Some(&CefString::from("direct")));
        } else {
            let _ = dict.set_string(
                Some(&CefString::from("mode")),
                Some(&CefString::from("fixed_servers")),
            );
            let _ = dict.set_string(Some(&CefString::from("server")), Some(&CefString::from(trimmed)));
        }
        if let Some(mut val) = value_create() {
            let mut d = dict;
            let _ = val.set_dictionary(Some(&mut d));
            let mut err = CefString::default();
            let _ = ctx.set_preference(Some(&proxy_key), Some(&mut val), Some(&mut err));
        }
    }));
}

// ---------- Public Manager API ----------

struct CefTabEntry {
    state: SharedTabState,
    hidden: bool,
    last_url: String,
    is_private: bool,
    last_resync: Instant,
}

/// High-level manager for `vEngine` Chromium/CEF 158 Windowless OSR browser tabs.
pub struct CefOsrManager {
    cef_dir: PathBuf,
    loaded_extension_count: usize,
    tabs: HashMap<u64, CefTabEntry>,
    events_tx: Sender<CefEvent>,
    events_rx: Receiver<CefEvent>,
    repaint_cb: Arc<dyn Fn() + Send + Sync>,
    shield: Arc<RwLock<VaneShieldEngine>>,
    veil_cfg: Arc<RwLock<VeilNetworkConfig>>,
    block_popups: Arc<AtomicBool>,
    dsp_cfg: Arc<RwLock<VaneAudioDspConfig>>,
    dsp_out: Arc<Mutex<Option<VaneAudioDspOutput>>>,
    spectrum: Arc<Mutex<Option<Arc<AudioSpectrumCapture>>>>,
    private_ctx: Arc<Mutex<Option<SendRequestContext>>>,
    next_shutdown_guard: Arc<AtomicU64>,
}

impl CefOsrManager {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        data_dir: &Path,
        dns: DnsProvider,
        extension_dirs: &[PathBuf],
        shield: Arc<RwLock<VaneShieldEngine>>,
        veil_cfg: VeilNetworkConfig,
        block_popups: bool,
        dsp_cfg: VaneAudioDspConfig,
        repaint_cb: Arc<dyn Fn() + Send + Sync>,
    ) -> Result<Self, String> {
        let loaded_extension_count = collect_valid_extension_dirs(extension_dirs).len();
        let cef_dir = init_cef_once(data_dir, dns, extension_dirs)?;
        let (events_tx, events_rx) = mpsc::channel();
        let dsp_out = VaneAudioDspOutput::try_open();
        Ok(Self {
            cef_dir,
            loaded_extension_count,
            tabs: HashMap::new(),
            events_tx,
            events_rx,
            repaint_cb,
            shield,
            veil_cfg: Arc::new(RwLock::new(veil_cfg)),
            block_popups: Arc::new(AtomicBool::new(block_popups)),
            dsp_cfg: Arc::new(RwLock::new(dsp_cfg)),
            dsp_out: Arc::new(Mutex::new(dsp_out)),
            spectrum: Arc::new(Mutex::new(None)),
            private_ctx: Arc::new(Mutex::new(None)),
            next_shutdown_guard: Arc::new(AtomicU64::new(0)),
        })
    }

    pub fn loaded_extension_count(&self) -> usize {
        self.loaded_extension_count
    }

    pub fn runtime_dir(&self) -> &Path {
        &self.cef_dir
    }

    pub fn runtime_version(&self) -> &'static str {
        "CEF 158.0.7 (vEngine D3D11 OSR)"
    }

    pub fn attach_spectrum(&self, cap: Arc<AudioSpectrumCapture>) {
        if let Ok(mut g) = self.spectrum.lock() {
            *g = Some(cap);
        }
    }

    pub fn set_block_popups(&self, block_popups: bool) {
        self.block_popups.store(block_popups, Ordering::Relaxed);
    }

    /// Updates Veil-only (private mode) region & proxy dynamically.
    pub fn update_veil_config(&self, cfg: VeilNetworkConfig) {
        let proxy = cfg.proxy_url.clone();
        if let Ok(mut g) = self.veil_cfg.write() {
            *g = cfg;
        }
        let ctx_slot = Arc::clone(&self.private_ctx);
        run_on_cef_ui(move || {
            if let Ok(g) = ctx_slot.lock() {
                if let Some(ref sc) = *g {
                    apply_proxy_to_context(&sc.0, &proxy);
                }
            }
        });
    }

    pub fn update_dsp_config(&self, cfg: VaneAudioDspConfig) {
        if let Ok(mut g) = self.dsp_cfg.write() {
            *g = cfg;
        }
    }

    pub fn active_tab_count(&self) -> usize {
        self.tabs.len()
    }

    pub fn has_tab(&self, tab_id: u64) -> bool {
        self.tabs.contains_key(&tab_id)
    }

    pub fn ensure_tab(
        &mut self,
        tab_id: u64,
        url: &str,
        is_private: bool,
        logical_w: f32,
        logical_h: f32,
        ppp: f32,
    ) {
        let lw = logical_w.round().max(64.0) as u32;
        let lh = logical_h.round().max(64.0) as u32;
        let dpr = ppp.clamp(1.0, 4.0);

        if let Some(entry) = self.tabs.get_mut(&tab_id) {
            let mut changed = false;
            if let Ok(mut vp) = entry.state.viewport.lock() {
                if vp.logical_w != lw || vp.logical_h != lh || (vp.ppp - dpr).abs() > 0.01 {
                    vp.logical_w = lw;
                    vp.logical_h = lh;
                    vp.ppp = dpr;
                    changed = true;
                }
            }
            let was_hidden = entry.hidden;
            if entry.hidden {
                entry.hidden = false;
            }
            let size_mismatch = !changed
                && !was_hidden
                && entry.last_resync.elapsed() >= Duration::from_millis(350)
                && entry.state.frame.lock().is_ok_and(|fb| {
                    fb.width > 0
                        && fb.height > 0
                        && ((fb.width as f32 - (lw as f32 * dpr)).abs() > 2.5
                            || (fb.height as f32 - (lh as f32 * dpr)).abs() > 2.5)
                });
            if was_hidden || changed || size_mismatch {
                entry.last_resync = Instant::now();
                let b_arc = Arc::clone(&entry.state.browser);
                run_on_cef_ui(move || {
                    if let Ok(g) = b_arc.lock() {
                        if let Some(ref sb) = *g {
                            if let Some(h) = sb.0.host() {
                                if was_hidden {
                                    h.was_hidden(0);
                                }
                                h.notify_screen_info_changed();
                                h.was_resized();
                                if was_hidden || size_mismatch {
                                    h.invalidate(PaintElementType::VIEW);
                                }
                            }
                        }
                    }
                });
            }
            return;
        }

        let state = SharedTabState {
            tab_id,
            is_private,
            viewport: Arc::new(Mutex::new(SharedViewport {
                logical_w: lw,
                logical_h: lh,
                ppp: dpr,
            })),
            frame: Arc::new(Mutex::new(CefFrameBuffer::default())),
            browser: Arc::new(Mutex::new(None)),
            page_url: Arc::new(Mutex::new(url.to_string())),
            events_tx: self.events_tx.clone(),
            repaint_cb: Arc::clone(&self.repaint_cb),
            shield: Arc::clone(&self.shield),
            veil_cfg: Arc::clone(&self.veil_cfg),
            block_popups: Arc::clone(&self.block_popups),
            dsp_cfg: Arc::clone(&self.dsp_cfg),
            dsp_out: Arc::clone(&self.dsp_out),
            spectrum: Arc::clone(&self.spectrum),
            closed: Arc::new(AtomicBool::new(false)),
        };

        let init_url = url.to_string();
        let entry_state = state.clone();
        let priv_flag = is_private;
        let priv_slot = Arc::clone(&self.private_ctx);
        let veil_proxy = self
            .veil_cfg
            .read()
            .map(|c| c.proxy_url.clone())
            .unwrap_or_default();

        let target_fps = detect_monitor_refresh_hz() as i32;
        run_on_cef_ui(move || {
            let win_info = WindowInfo::default().set_as_windowless(cef::sys::HWND(std::ptr::null_mut()));
            let browser_settings = BrowserSettings {
                size: std::mem::size_of::<cef::sys::_cef_browser_settings_t>(),
                windowless_frame_rate: target_fps,
                javascript: State::ENABLED,
                local_storage: State::ENABLED,
                webgl: State::ENABLED,
                background_color: 0xFFFF_FFFF,
                ..Default::default()
            };
            let mut client = VaneCefClient::new(
                entry_state,
                Arc::new(Mutex::new(VaneAudioDspProcessor::new(48_000.0))),
                Arc::new(Mutex::new(48_000)),
                Arc::new(Mutex::new(2)),
                Arc::new(Mutex::new(Vec::with_capacity(2048))),
            );
            let mut deferred_proxy: Option<(SendRequestContext, String)> = None;
            let mut req_ctx = if priv_flag {
                let mut slot = priv_slot.lock().ok();
                let existing = slot
                    .as_ref()
                    .and_then(|g| g.as_ref().map(|s| s.0.clone()));
                if let Some(c) = existing {
                    Some(c)
                } else {
                    let rcs = RequestContextSettings {
                        size: std::mem::size_of::<cef::sys::_cef_request_context_settings_t>(),
                        cache_path: CefString::default(), // Empty cache_path = strictly in-memory ephemeral Veil session
                        persist_session_cookies: 0,
                        ..Default::default()
                    };
                    let created = request_context_create_context(Some(&rcs), None);
                    if let Some(ref c) = created {
                        if !veil_proxy.trim().is_empty() {
                            deferred_proxy = Some((SendRequestContext(c.clone()), veil_proxy.clone()));
                        }
                        if let Some(ref mut g) = slot {
                            **g = Some(SendRequestContext(c.clone()));
                        }
                    }
                    created
                }
            } else {
                None
            };
            let url_str = CefString::from(init_url.as_str());
            let _ = browser_host_create_browser(
                Some(&win_info),
                Some(&mut client),
                Some(&url_str),
                Some(&browser_settings),
                None,
                req_ctx.as_mut(),
            );
            if let Some((ctx_wrap, proxy_val)) = deferred_proxy {
                run_on_cef_ui(move || {
                    apply_proxy_to_context(&ctx_wrap.0, &proxy_val);
                });
            }
        });

        self.tabs.insert(
            tab_id,
            CefTabEntry {
                state,
                hidden: false,
                last_url: url.to_string(),
                is_private,
                last_resync: Instant::now(),
            },
        );
    }

    pub fn navigate(&mut self, tab_id: u64, url: &str) {
        let Some(entry) = self.tabs.get_mut(&tab_id) else {
            return;
        };
        entry.last_url = url.to_string();
        if let Ok(mut g) = entry.state.page_url.lock() {
            *g = url.to_string();
        }
        let b_arc = Arc::clone(&entry.state.browser);
        let u = url.to_string();
        run_on_cef_ui(move || {
            if let Ok(g) = b_arc.lock() {
                if let Some(ref sb) = *g {
                    if let Some(f) = sb.0.main_frame() {
                        f.load_url(Some(&CefString::from(u.as_str())));
                    }
                }
            }
        });
    }

    pub fn sync_visible_tabs(&mut self, visible_ids: &[u64]) {
        for (&tid, entry) in self.tabs.iter_mut() {
            let should_hide = !visible_ids.contains(&tid);
            if entry.hidden != should_hide {
                entry.hidden = should_hide;
                let b_arc = Arc::clone(&entry.state.browser);
                run_on_cef_ui(move || {
                    if let Ok(g) = b_arc.lock() {
                        if let Some(ref sb) = *g {
                            if let Some(h) = sb.0.host() {
                                h.was_hidden(if should_hide { 1 } else { 0 });
                            }
                        }
                    }
                });
            }
        }
    }

    pub fn go_back(&self, tab_id: u64) {
        self.with_browser(tab_id, |b| {
            if b.can_go_back() != 0 {
                b.go_back();
            }
        });
    }

    pub fn go_forward(&self, tab_id: u64) {
        self.with_browser(tab_id, |b| {
            if b.can_go_forward() != 0 {
                b.go_forward();
            }
        });
    }

    pub fn reload(&self, tab_id: u64) {
        self.with_browser(tab_id, |b| b.reload());
    }

    pub fn stop(&self, tab_id: u64) {
        self.with_browser(tab_id, |b| b.stop_load());
    }

    pub fn set_zoom_level(&self, tab_id: u64, zoom_level: f64) {
        self.with_browser(tab_id, move |b| {
            if let Some(h) = b.host() {
                h.set_zoom_level(zoom_level);
            }
        });
    }

    pub fn exec_js(&self, tab_id: u64, script: &str) {
        let code = script.to_string();
        self.with_browser(tab_id, move |b| {
            if let Some(f) = b.main_frame() {
                let s = CefString::from(code.as_str());
                let empty = CefString::default();
                f.execute_java_script(Some(&s), Some(&empty), 0);
            }
        });
    }

    pub fn open_devtools(&self, tab_id: u64) {
        self.with_browser(tab_id, |b| {
            if let Some(h) = b.host() {
                let win_info =
                    WindowInfo::default().set_as_popup(cef::sys::HWND(std::ptr::null_mut()), "Vane Developer Tools");
                let settings = BrowserSettings::default();
                h.show_dev_tools(Some(&win_info), None, Some(&settings), None);
            }
        });
    }

    pub fn send_focus(&self, tab_id: u64, focus: bool) {
        self.with_browser(tab_id, move |b| {
            if let Some(h) = b.host() {
                h.set_focus(if focus { 1 } else { 0 });
            }
        });
    }

    pub fn send_mouse_move(&self, tab_id: u64, x: i32, y: i32, modifiers: u32, leave: bool) {
        self.with_browser(tab_id, move |b| {
            if let Some(h) = b.host() {
                let ev = MouseEvent { x, y, modifiers };
                h.send_mouse_move_event(Some(&ev), if leave { 1 } else { 0 });
            }
        });
    }

    pub fn send_mouse_click(
        &self,
        tab_id: u64,
        x: i32,
        y: i32,
        button: MouseButtonType,
        mouse_up: bool,
        click_count: i32,
        modifiers: u32,
    ) {
        self.with_browser(tab_id, move |b| {
            if let Some(h) = b.host() {
                let ev = MouseEvent { x, y, modifiers };
                h.send_mouse_click_event(
                    Some(&ev),
                    button,
                    if mouse_up { 1 } else { 0 },
                    click_count.max(1),
                );
            }
        });
    }

    pub fn send_mouse_wheel(&self, tab_id: u64, x: i32, y: i32, dx: i32, dy: i32, modifiers: u32) {
        self.with_browser(tab_id, move |b| {
            if let Some(h) = b.host() {
                let ev = MouseEvent { x, y, modifiers };
                h.send_mouse_wheel_event(Some(&ev), dx, dy);
            }
        });
    }

    pub fn send_key_event(&self, tab_id: u64, vk: i32, down: bool, modifiers: u32) {
        self.with_browser(tab_id, move |b| {
            if let Some(h) = b.host() {
                let ev = KeyEvent {
                    size: std::mem::size_of::<cef::sys::_cef_key_event_t>(),
                    type_: if down {
                        KeyEventType::RAWKEYDOWN
                    } else {
                        KeyEventType::KEYUP
                    },
                    modifiers,
                    windows_key_code: vk,
                    native_key_code: 0,
                    is_system_key: 0,
                    character: 0,
                    unmodified_character: 0,
                    focus_on_editable_field: 0,
                };
                h.send_key_event(Some(&ev));
            }
        });
    }

    pub fn send_char_event(&self, tab_id: u64, ch: char, modifiers: u32) {
        let mut utf16 = [0u16; 2];
        let units = ch.encode_utf16(&mut utf16).to_vec();
        self.with_browser(tab_id, move |b| {
            if let Some(h) = b.host() {
                for code in &units {
                    let ev = KeyEvent {
                        size: std::mem::size_of::<cef::sys::_cef_key_event_t>(),
                        type_: KeyEventType::CHAR,
                        modifiers,
                        windows_key_code: *code as i32,
                        native_key_code: 0,
                        is_system_key: 0,
                        character: *code,
                        unmodified_character: *code,
                        focus_on_editable_field: 0,
                    };
                    h.send_key_event(Some(&ev));
                }
            }
        });
    }

    pub fn close_tab(&mut self, tab_id: u64) {
        if let Some(entry) = self.tabs.remove(&tab_id) {
            entry.state.closed.store(true, Ordering::Release);
            let b_arc = Arc::clone(&entry.state.browser);
            run_on_cef_ui(move || {
                if let Ok(g) = b_arc.lock() {
                    if let Some(ref sb) = *g {
                        if let Some(h) = sb.0.host() {
                            h.close_browser(1);
                        }
                    }
                }
            });
        }
    }

    pub fn media_toggle_play(&self, tab_id: u64) {
        self.exec_js(
            tab_id,
            "(function(){var v=document.querySelector('video.html5-main-video')||document.querySelector('video')||document.querySelector('audio');if(v){if(v.paused){v.play().catch(function(){});}else{v.pause();}}})();",
        );
    }

    pub fn media_toggle_mute(&self, tab_id: u64) {
        self.exec_js(
            tab_id,
            "(function(){var v=document.querySelector('video.html5-main-video')||document.querySelector('video')||document.querySelector('audio');if(v){v.muted=!v.muted;}})();",
        );
    }

    pub fn media_next(&self, tab_id: u64) {
        self.exec_js(
            tab_id,
            "(function(){var b=document.querySelector('.ytp-next-button, [aria-label*=\"Next\" i], [data-testid=\"control-button-skip-forward\"]');if(b){b.click();return;}var v=document.querySelector('video');if(v&&isFinite(v.duration)){v.currentTime=Math.min(v.duration,v.currentTime+10);}})();",
        );
    }

    pub fn media_prev(&self, tab_id: u64) {
        self.exec_js(
            tab_id,
            "(function(){var b=document.querySelector('.ytp-prev-button, [aria-label*=\"Previous\" i], [data-testid=\"control-button-skip-back\"]');if(b){b.click();return;}var v=document.querySelector('video');if(v){v.currentTime=Math.max(0,v.currentTime-10);}})();",
        );
    }

    pub fn media_seek(&self, tab_id: u64, ratio: f64) {
        let r = ratio.clamp(0.0, 1.0);
        self.exec_js(
            tab_id,
            &format!(
                "(function(){{var v=document.querySelector('video.html5-main-video')||document.querySelector('video')||document.querySelector('audio');if(v&&isFinite(v.duration)&&v.duration>0){{v.currentTime=v.duration*{r:.6};}}}})();"
            ),
        );
    }

    pub fn media_set_pip_layout(&self, tab_id: u64, active: bool) {
        if active {
            self.exec_js(
                tab_id,
                r#"(function(){
  try {
    if (window.__vanePipTimer) { clearInterval(window.__vanePipTimer); window.__vanePipTimer = null; }
    function markVideo() {
      try {
        var old = document.querySelectorAll('[data-vane-pip-video],[data-vane-pip-ancestor]');
        for (var i = 0; i < old.length; i++) {
          old[i].removeAttribute('data-vane-pip-video');
          old[i].removeAttribute('data-vane-pip-ancestor');
        }
        var vids = Array.prototype.slice.call(document.querySelectorAll('video'));
        var chosen = document.querySelector('video.html5-main-video');
        if (!chosen || chosen.paused) {
          for (var j = 0; j < vids.length; j++) {
            if (!vids[j].paused && !vids[j].ended && vids[j].readyState > 0) { chosen = vids[j]; break; }
          }
        }
        if (!chosen) {
          var bestArea = 0;
          for (var k = 0; k < vids.length; k++) {
            var r = vids[k].getBoundingClientRect();
            var area = r.width * r.height;
            if (area > bestArea) { bestArea = area; chosen = vids[k]; }
          }
        }
        if (!chosen) return;
        chosen.setAttribute('data-vane-pip-video', '1');
        var cur = chosen.parentElement;
        while (cur && cur !== document.documentElement) {
          cur.setAttribute('data-vane-pip-ancestor', '1');
          cur = cur.parentElement;
        }
      } catch (_) {}
    }
    var id = '__vane_pip_style__';
    var s = document.getElementById(id);
    if (!s) {
      s = document.createElement('style');
      s.id = id;
      (document.head || document.documentElement).appendChild(s);
    }
    s.textContent =
      'html, body { margin: 0 !important; padding: 0 !important; overflow: hidden !important; background: #000 !important; width: 100vw !important; height: 100vh !important; }' +
      'body *:not([data-vane-pip-ancestor="1"]):not([data-vane-pip-video="1"]) { display: none !important; visibility: hidden !important; opacity: 0 !important; pointer-events: none !important; }' +
      '[data-vane-pip-ancestor="1"] { position: fixed !important; inset: 0 !important; top: 0 !important; left: 0 !important; right: 0 !important; bottom: 0 !important; width: 100vw !important; height: 100vh !important; max-width: 100vw !important; max-height: 100vh !important; min-width: 0 !important; min-height: 0 !important; margin: 0 !important; padding: 0 !important; border: 0 !important; transform: none !important; filter: none !important; clip-path: none !important; contain: none !important; background: #000 !important; overflow: hidden !important; z-index: 2147483647 !important; visibility: visible !important; opacity: 1 !important; }' +
      'video[data-vane-pip-video="1"] { position: fixed !important; inset: 0 !important; top: 0 !important; left: 0 !important; width: 100vw !important; height: 100vh !important; max-width: 100vw !important; max-height: 100vh !important; object-fit: contain !important; background: #000 !important; transform: none !important; visibility: visible !important; opacity: 1 !important; display: block !important; }';
    markVideo();
    window.__vanePipTimer = setInterval(markVideo, 500);
  } catch (_) {}
})();"#,
            );
        } else {
            self.exec_js(
                tab_id,
                r#"(function(){
  try {
    if (window.__vanePipTimer) { clearInterval(window.__vanePipTimer); window.__vanePipTimer = null; }
    var s = document.getElementById('__vane_pip_style__');
    if (s) s.remove();
    var old = document.querySelectorAll('[data-vane-pip-video],[data-vane-pip-ancestor]');
    for (var i = 0; i < old.length; i++) {
      old[i].removeAttribute('data-vane-pip-video');
      old[i].removeAttribute('data-vane-pip-ancestor');
    }
    if (document.documentElement) document.documentElement.style.overflow = '';
    if (document.body) document.body.style.overflow = '';
    window.dispatchEvent(new Event('resize'));
  } catch (_) {}
})();"#,
            );
        }
    }

    pub fn is_private_tab(&self, tab_id: u64) -> bool {
        self.tabs.get(&tab_id).is_some_and(|e| e.is_private)
    }

    pub fn target_fps(&self) -> u32 {
        detect_monitor_refresh_hz()
    }

    pub fn copy(&self, tab_id: u64) {
        self.with_browser(tab_id, |b| {
            if let Some(f) = b.focused_frame().or_else(|| b.main_frame()) {
                f.copy();
            }
        });
    }

    pub fn cut(&self, tab_id: u64) {
        self.with_browser(tab_id, |b| {
            if let Some(f) = b.focused_frame().or_else(|| b.main_frame()) {
                f.cut();
            }
        });
    }

    pub fn paste(&self, tab_id: u64) {
        self.with_browser(tab_id, |b| {
            if let Some(f) = b.focused_frame().or_else(|| b.main_frame()) {
                f.paste();
            }
        });
    }

    pub fn select_all(&self, tab_id: u64) {
        self.with_browser(tab_id, |b| {
            if let Some(f) = b.focused_frame().or_else(|| b.main_frame()) {
                f.select_all();
            }
        });
    }

    pub fn undo(&self, tab_id: u64) {
        self.with_browser(tab_id, |b| {
            if let Some(f) = b.focused_frame().or_else(|| b.main_frame()) {
                f.undo();
            }
        });
    }

    pub fn redo(&self, tab_id: u64) {
        self.with_browser(tab_id, |b| {
            if let Some(f) = b.focused_frame().or_else(|| b.main_frame()) {
                f.redo();
            }
        });
    }

    pub fn exit_fullscreen(&self, tab_id: u64) {
        self.exec_js(tab_id, "if (document.fullscreenElement) { document.exitFullscreen().catch(()=>{}); }");
    }

    /// Zero-allocation dirty-rect frame fetcher: writes either only the changed
    /// sub-rectangle (`CefFrameUpdate::Partial`) or the full frame (`CefFrameUpdate::Full`)
    /// into caller-owned `out_rgba`.
    pub fn take_frame_update_into(
        &self,
        tab_id: u64,
        last_gen: u64,
        out_rgba: &mut Vec<u8>,
    ) -> Option<CefFrameUpdate> {
        let entry = self.tabs.get(&tab_id)?;
        let mut fb = entry.state.frame.lock().ok()?;
        if fb.generation == last_gen || fb.width == 0 || fb.height == 0 || fb.rgba.is_empty() {
            return None;
        }
        let gen = fb.generation;
        if last_gen > 0 && !fb.full_dirty {
            if let Some((rx, ry, rw, rh)) = fb.dirty_box.take() {
                let stride = (fb.width as usize) * 4;
                let row_bytes = (rw as usize) * 4;
                let x_off = (rx as usize) * 4;
                out_rgba.clear();
                out_rgba.reserve(row_bytes * rh as usize);
                for row in 0..rh as usize {
                    let base = (ry as usize + row) * stride + x_off;
                    if base + row_bytes > fb.rgba.len() {
                        break;
                    }
                    out_rgba.extend_from_slice(&fb.rgba[base..base + row_bytes]);
                }
                return Some(CefFrameUpdate::Partial {
                    x: rx,
                    y: ry,
                    width: rw,
                    height: rh,
                    generation: gen,
                });
            }
        }
        fb.full_dirty = false;
        fb.dirty_box = None;
        out_rgba.clear();
        out_rgba.extend_from_slice(&fb.rgba);
        Some(CefFrameUpdate::Full {
            width: fb.width,
            height: fb.height,
            generation: gen,
        })
    }

    pub fn take_frame_if_updated(
        &self,
        tab_id: u64,
        last_gen: u64,
    ) -> Option<(u32, u32, Vec<u8>, u64)> {
        let entry = self.tabs.get(&tab_id)?;
        let fb = entry.state.frame.lock().ok()?;
        if fb.generation == last_gen || fb.width == 0 || fb.height == 0 || fb.rgba.is_empty() {
            return None;
        }
        Some((fb.width, fb.height, fb.rgba.clone(), fb.generation))
    }

    pub fn poll_events(&self) -> Vec<CefEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.events_rx.try_recv() {
            out.push(ev);
        }
        out
    }

    pub fn last_url(&self, tab_id: u64) -> Option<String> {
        self.tabs.get(&tab_id).map(|e| e.last_url.clone())
    }

    fn with_browser<F: FnOnce(&Browser) + Send + 'static>(&self, tab_id: u64, f: F) {
        let Some(entry) = self.tabs.get(&tab_id) else {
            return;
        };
        let b_arc = Arc::clone(&entry.state.browser);
        run_on_cef_ui(move || {
            if let Ok(g) = b_arc.lock() {
                if let Some(ref sb) = *g {
                    f(&sb.0);
                }
            }
        });
    }

    pub fn shutdown(&mut self) {
        if CEF_SHUTDOWN_DONE.swap(true, Ordering::AcqRel) {
            return;
        }
        let closed_flags: Vec<Arc<AtomicBool>> = self
            .tabs
            .values()
            .map(|e| Arc::clone(&e.state.closed))
            .collect();
        let tab_ids: Vec<u64> = self.tabs.keys().copied().collect();
        for tid in tab_ids {
            self.close_tab(tid);
        }
        let deadline = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < deadline {
            if closed_flags.iter().all(|f| f.load(Ordering::Acquire)) {
                break;
            }
            std::thread::sleep(Duration::from_millis(16));
        }
        // Explicitly release all CEF ref-counted objects BEFORE cef::shutdown() to prevent teardown crashes.
        self.tabs.clear();
        if let Ok(mut g) = self.private_ctx.lock() {
            *g = None;
        }
        // Flush any queued UI-thread tasks with a barrier before tearing down CEF.
        let (tx, rx) = mpsc::sync_channel::<()>(1);
        run_on_cef_ui(move || {
            let _ = tx.send(());
        });
        let _ = rx.recv_timeout(Duration::from_millis(500));
        let _ = self.next_shutdown_guard.fetch_add(1, Ordering::Relaxed);
        shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_bgra_to_rgba_correctly() {
        let src = [10u8, 20, 30, 255, 100, 150, 200, 128];
        let mut dst = Vec::new();
        copy_bgra_to_rgba(&src, &mut dst);
        assert_eq!(dst, vec![30, 20, 10, 255, 200, 150, 100, 128]);
    }

    #[test]
    fn composites_popup_over_view_buffer() {
        let mut fb = CefFrameBuffer {
            width: 2,
            height: 2,
            rgba: vec![0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 0, 255],
            generation: 1,
            dirty_box: None,
            full_dirty: false,
            popup_shown: true,
            popup_rect: (1, 0, 1, 1),
            popup_width: 1,
            popup_height: 1,
            popup_rgba: vec![255, 128, 64, 255],
        };
        fb.composite_popup();
        assert_eq!(&fb.rgba[0..4], &[0, 0, 0, 255]);
        assert_eq!(&fb.rgba[4..8], &[255, 128, 64, 255]);
    }

    #[test]
    fn subrect_bgra_swizzle_updates_only_target_region() {
        // 2x2 BGRA source: all pixels different
        let src = [
            10u8, 20, 30, 255,   40, 50, 60, 255,
            70, 80, 90, 255,     100, 110, 120, 255,
        ];
        let mut dst = vec![0u8; 16];
        copy_bgra_subrect_to_rgba(&src, 2, 1, 1, 1, 1, &mut dst);
        assert_eq!(&dst[0..12], &[0u8; 12]);
        assert_eq!(&dst[12..16], &[120, 110, 100, 255]);
    }

    #[test]
    fn monitor_refresh_rate_is_clamped_sensibly() {
        let hz = detect_monitor_refresh_hz();
        assert!((60..=144).contains(&hz), "unexpected refresh rate: {hz}");
    }

    #[test]
    fn doh_templates_match_providers() {
        assert!(doh_template_for(DnsProvider::Cloudflare).contains("cloudflare-dns.com"));
        assert!(doh_template_for(DnsProvider::Quad9).contains("quad9.net"));
        assert!(doh_template_for(DnsProvider::Google).contains("dns.google"));
        assert!(doh_template_for(DnsProvider::System).is_empty());
    }

    #[test]
    fn rewrites_localized_google_only_without_loop() {
        let out = rewrite_google_url_for_veil(
            "https://www.google.co.id/search?q=rust+browser",
            VeilRegion::Switzerland,
        )
        .unwrap();
        assert!(out.starts_with("https://www.google.com/search?q=rust+browser"));
        assert!(out.contains("gl=ch") && out.contains("ncr=1"));
        assert!(rewrite_google_url_for_veil(&out, VeilRegion::Switzerland).is_none());
        assert!(rewrite_google_url_for_veil(
            "https://www.google.co.id/search?q=test",
            VeilRegion::Off
        )
        .is_none());
    }
}
