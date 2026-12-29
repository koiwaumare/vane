pub mod adblock_update;
pub mod app_update;
pub mod audio_viz;
pub mod backend;
pub mod capture;
pub mod cef_osr;
pub mod cws;
pub mod favicon;
pub mod fx;
pub mod internal_pages;
pub mod news;
pub mod pdf;
pub mod song_rec;
pub mod suggest;
pub mod vault_store;
pub mod vengine;
pub mod vengine_core;
pub mod vmodulo;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use raw_window_handle::HasWindowHandle;
use vane_core::{
    is_vane_url, DnsProvider, LoadedExtension, SecurityDefenseConfig, ShieldConfig, ShieldEngine,
    WindowSurfaceStyle,
};
use wry::dpi::{PhysicalPosition, PhysicalSize};
use wry::{
    NewWindowResponse, PageLoadEvent, PermissionKind, PermissionResponse, Rect, WebContext,
    WebView, WebViewBuilder,
};

#[cfg(target_os = "windows")]
use wry::{MemoryUsageLevel, ScrollBarStyle, Theme, WebViewBuilderExtWindows, WebViewExtWindows};

pub use adblock_update::{AdblockUpdateChecker, AdblockUpdateStatus};
pub use app_update::{
    launch_apply_script_and_exit, parse_sha256sums, parse_vane_release_json, sha256_hex,
    AppUpdatePhase, AppUpdateStatus, AppUpdater,
};
pub use song_rec::{
    crc32_ieee, fingerprint_pcm_16k, parse_recognition_response, SongMatch, SongRecEvent,
    SongRecognizer,
};
pub use audio_viz::{
    AudioSpectrumCapture, SpectrumSnapshot, VaneAudioDspConfig, VaneAudioDspOutput,
    VaneAudioDspProcessor, NUM_VIZ_BANDS,
};
pub use backend::{
    compute_card_grid_layout, compute_hero_flex_layout, eval_repl_snippet, is_drm_only_host,
    is_heavy_webapp_host, parse_html as parse_sdk_html, VCardItem, VColor, VDecodedImage,
    VFormField, VHttpMethod, VInlineSpan, VJsConsoleEntry, VJsExecutionReport, VLayoutRect,
    VMediaHero, VNetClient, VNetRequest, VRenderBlock, VRenderDocument, VRenderMFetcher,
    VRenderPipeline, VANE_SDK_VERSION,
};
pub use cef_osr::{
    collect_valid_extension_dirs, detect_monitor_refresh_hz, find_cef_runtime_dir,
    prepare_cef_dll_directory, rewrite_google_url_for_veil, CefCursorKind, CefEvent,
    CefFrameUpdate, CefOsrManager, MouseButtonType, ShieldCategory, ShieldMode,
    VaneShieldEngine, VeilNetworkConfig,
};
pub use capture::{
    capture_screen_rect_physical, capture_window_rect, copy_image_file_to_clipboard,
    copy_png_base64_to_clipboard, copy_rgba_to_windows_clipboard, crop_captured_to_png_bytes,
    desktop_fallback_rgb, desktop_primary_screen_bounds, fetch_url_bytes_winhttp,
    query_window_screen_rect, read_image_dims_from_bytes, read_windows_desktop_wallpaper_bytes,
    read_windows_clipboard_text, save_rgba_as_jpeg, save_rgba_as_pdf, save_rgba_as_png,
    vane_captures_dir, CapturedFrame,
};
pub use cws::{
    discard_staged_extension, finalize_staged_extension, parse_cws_extension_id,
    prompt_pick_extension_folder, read_cws_id_marker, sanitize_unpacked_extension,
    strip_crx_header_to_zip, uninstall_extension_folder, CwsInstallEvent, CwsInstaller,
    FeaturedExtension, CWS_FEATURED_EXTENSIONS, UBLOCK_LITE_CWS_ID,
};
pub use favicon::{FaviconImage, FaviconLoader};
pub use fx::FxRatesFetcher;
pub use internal_pages::{
    build_internal_page_html, build_media_insights_html, ExtensionCardData, InternalPageData,
};
pub use vengine::{
    build_vengine_report, vengine_schematic_svg, VEngineArchitectureReport, VEngineSubsystem,
};
pub use vmodulo::{
    build_vmodulo_runtime, vmodulo_schematic_svg, VModuloDescriptor, VModuloRuntime,
};
pub use vengine_core::{
    compute_layout, parse_css, parse_html, resolve_styles, run_native_benchmark,
    VComputedStyle, VCssRule, VDomNode, VEngineNativeBench, VHtmlDocument, VLayoutBox,
    VNetRuleTrie, VNodeKind,
};

/// Decodes a PNG extension icon (up to 2 MB) and resizes it down to at most 64x64 RGBA.
pub fn decode_icon_png_rgba(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let bytes = fs::read(path).ok()?;
    if bytes.is_empty() || bytes.len() > 2 * 1024 * 1024 {
        return None;
    }
    let img = image::load_from_memory(&bytes).ok()?.into_rgba8();
    let resized = if img.width() > 64 || img.height() > 64 {
        image::imageops::resize(&img, 64, 64, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    Some((resized.width(), resized.height(), resized.into_raw()))
}

/// Decodes an embedded PNG asset at native resolution into RGBA8 pixels.
pub fn decode_png_rgba_full(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}
pub use news::{
    NewsFetcher, NewsItem, WallpaperPhoto, NEWS_CATEGORIES, NEWS_REGIONS,
};
pub use pdf::{
    decode_base64, prompt_open_pdf_dialog, prompt_save_pdf_dialog, read_pdf_base64,
    register_windows_pdf_context_menu, save_pdf_from_base64,
};
pub use suggest::{SearchSuggester, SuggestResult};
pub use vault_store::{load_vault, save_vault};
pub use vengine::{default_cef_runtime_dir, detect_vengine_status, VEngineHost, VEngineStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContentRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl ContentRect {
    pub fn from_logical(x: f32, y: f32, w: f32, h: f32, ppp: f32) -> Self {
        let scale = if ppp > 0.0 { ppp } else { 1.0 };
        Self {
            x: (x * scale).round() as i32,
            y: (y * scale).round() as i32,
            width: ((w * scale).round() as i32).max(1),
            height: ((h * scale).round() as i32).max(1),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct MediaInfo {
    pub playing: bool,
    pub muted: bool,
    pub title: String,
    pub artist: String,
    pub active: bool,
    pub has_video: bool,
    pub in_pip: bool,
    pub current_time: f64,
    pub duration: f64,
}

#[derive(Debug, Clone, Default)]
pub struct ContextMenuInfo {
    pub x: f32,
    pub y: f32,
    pub link_url: String,
    pub img_url: String,
    pub selected_text: String,
    pub is_editable: bool,
    pub can_back: bool,
    pub can_forward: bool,
    pub page_url: String,
    pub media_tag: String,
}

#[derive(Debug, Clone)]
pub enum EngineEvent {
    TitleChanged { tab_id: u64, title: String },
    UrlChanged { tab_id: u64, url: String },
    LoadStarted { tab_id: u64 },
    LoadFinished { tab_id: u64, url: String },
    OpenNewTab { url: String, opener_tab_id: u64, is_private: bool },
    NavigateRequested { tab_id: u64, input: String },
    Command { tab_id: u64, command: String },
    DownloadStarted { id: u64, url: String, filename: String, path: String },
    DownloadStateChanged {
        id: u64,
        status: vane_core::DownloadStatus,
        received_bytes: u64,
        total_bytes: u64,
    },
    DownloadCompleted { url: String, path: Option<String>, success: bool },
    TrackerBlocked { tab_id: u64, rule: String },
    PopupBlocked { tab_id: u64, rule: String },
    MediaStateChanged { tab_id: u64, media: MediaInfo },
    PipReturnToTab { tab_id: u64 },
    AudioLevel { tab_id: u64, level: f32, bands: [f32; 16] },
    ContextMenuRequested { tab_id: u64, info: ContextMenuInfo },
    FullScreenChanged { tab_id: u64, active: bool },
    TabHeartbeat { tab_id: u64, js_heap_mb: f32 },
    PageContextExtracted { tab_id: u64, title: String, url: String, snippet: String },
    DevToolsLog { tab_id: u64, level: String, text: String },
    DevToolsNet { tab_id: u64, method: String, url: String, status: u16, ms: u32 },
    DevToolsSnapshot { tab_id: u64, dom_tree: String, storage: String, source: String },
    CopyImagePng { b64: String },
    SavePdfRequested { filename: String, b64: String },
    NewtabSuggestRequested { tab_id: u64, query: String },
    NotesSaveRequested { json: String },
    CaptureCompleted {
        tab_id: u64,
        mode: String,
        format: String,
        file_path: String,
        width: u32,
        height: u32,
        size_bytes: u64,
        error: Option<String>,
    },
    Notice { message: String, is_error: bool },
}

pub fn webview2_runtime_version() -> Result<String, String> {
    wry::webview_version().map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Default)]
pub struct RuntimeProcessStats {
    pub main_pid: u32,
    pub main_ram_mb: f32,
    pub child_process_count: usize,
    pub child_ram_mb: f32,
}

/// Registers an explicit Windows AppUserModelID so Taskbar, Task Manager, and Volume Mixer
/// identify Vane as its own desktop application with its embedded icon and display name.
pub fn init_windows_app_identity() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
        let app_id: Vec<u16> = "Vane.Browser.Desktop\0".encode_utf16().collect();
        let _ = SetCurrentProcessExplicitAppUserModelID(app_id.as_ptr());
    }
}

/// Nudges Windows Explorer to flush its cached exe icon thumbnail for Vane.exe.
pub fn notify_windows_icon_cache_refresh() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
        SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, core::ptr::null(), core::ptr::null());
    }
}

/// Sets the Win32 window class background brush to match Vane's light/dark
/// canvas so window resize exposures NEVER flash black.
pub fn set_window_canvas_brush<W: HasWindowHandle>(parent: &W, dark_mode: bool) {
    #[cfg(windows)]
    unsafe {
        use raw_window_handle::RawWindowHandle;
        use windows_sys::Win32::Graphics::Gdi::CreateSolidBrush;
        use windows_sys::Win32::UI::WindowsAndMessaging::{SetClassLongPtrW, GCLP_HBRBACKGROUND};
        if let Ok(wh) = parent.window_handle() {
            if let RawWindowHandle::Win32(h) = wh.as_raw() {
                let hwnd = h.hwnd.get() as windows_sys::Win32::Foundation::HWND;
                // Win32 COLORREF is 0x00BBGGRR
                let colorref: u32 = if dark_mode { 0x001B_1919 } else { 0x00FF_FFFF };
                let brush = CreateSolidBrush(colorref);
                if !brush.is_null() {
                    let _ = SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, brush as isize);
                }
            }
        }
    }
    #[cfg(not(windows))]
    let _ = (parent, dark_mode);
}

/// Queries live Windows Working Set memory for the Vane shell process and all descendant
/// Chromium (WebView2) renderer, GPU, network, and media helper processes.
pub fn collect_runtime_process_stats() -> RuntimeProcessStats {
    #[cfg(windows)]
    unsafe {
        use core::mem::{size_of, zeroed};
        use std::collections::VecDeque;
        use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        };
        use windows_sys::Win32::System::ProcessStatus::{
            K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS,
        };
        use windows_sys::Win32::System::Threading::{
            GetCurrentProcessId, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
        };

        let query_ws_mb = |pid: u32| -> f32 {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return 0.0;
            }
            let mut pmc: PROCESS_MEMORY_COUNTERS = zeroed();
            pmc.cb = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
            let ok = K32GetProcessMemoryInfo(h, &mut pmc, pmc.cb);
            let _ = CloseHandle(h);
            if ok != 0 {
                pmc.WorkingSetSize as f32 / (1024.0 * 1024.0)
            } else {
                0.0
            }
        };

        let main_pid = GetCurrentProcessId();
        let main_ram_mb = query_ws_mb(main_pid);

        let mut edges: Vec<(u32, u32)> = Vec::new();
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap != INVALID_HANDLE_VALUE {
            let mut entry: PROCESSENTRY32W = zeroed();
            entry.dwSize = size_of::<PROCESSENTRY32W>() as u32;
            if Process32FirstW(snap, &mut entry) != 0 {
                loop {
                    edges.push((entry.th32ProcessID, entry.th32ParentProcessID));
                    if Process32NextW(snap, &mut entry) == 0 {
                        break;
                    }
                }
            }
            let _ = CloseHandle(snap);
        }

        // BFS from main_pid over (pid, parent_pid) to capture direct & grandchild WebView2 processes
        let mut visited: HashSet<u32> = HashSet::new();
        let mut queue: VecDeque<u32> = VecDeque::new();
        visited.insert(main_pid);
        queue.push_back(main_pid);

        let mut child_process_count = 0usize;
        let mut child_ram_mb = 0.0_f32;
        while let Some(parent) = queue.pop_front() {
            for &(pid, ppid) in &edges {
                if ppid == parent && visited.insert(pid) {
                    queue.push_back(pid);
                    child_process_count += 1;
                    child_ram_mb += query_ws_mb(pid);
                }
            }
        }

        RuntimeProcessStats {
            main_pid,
            main_ram_mb,
            child_process_count,
            child_ram_mb,
        }
    }
    #[cfg(not(windows))]
    {
        RuntimeProcessStats::default()
    }
}

pub fn ensure_parent_clips_children<W: HasWindowHandle>(parent: &W) {
    #[cfg(windows)]
    if let Ok(wh) = parent.window_handle() {
        if let raw_window_handle::RawWindowHandle::Win32(handle) = wh.as_raw() {
            let hwnd = handle.hwnd.get() as windows_sys::Win32::Foundation::HWND;
            if !hwnd.is_null() {
                unsafe {
                    use windows_sys::Win32::UI::WindowsAndMessaging::{
                        GetWindowLongPtrW, SetWindowLongPtrW, GWL_STYLE, WS_CLIPCHILDREN,
                    };
                    let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
                    let desired = style | WS_CLIPCHILDREN as isize;
                    if style != desired {
                        SetWindowLongPtrW(hwnd, GWL_STYLE, desired);
                    }
                }
            }
        }
    }
    #[cfg(not(windows))]
    let _ = parent;
}

pub fn configure_native_window_frame<W: HasWindowHandle>(
    parent: &W,
    dark_mode: bool,
    border_rgb: [u8; 3],
) {
    ensure_parent_clips_children(parent);
    #[cfg(windows)]
    if let Ok(wh) = parent.window_handle() {
        if let raw_window_handle::RawWindowHandle::Win32(handle) = wh.as_raw() {
            let hwnd = handle.hwnd.get() as windows_sys::Win32::Foundation::HWND;
            if !hwnd.is_null() {
                unsafe {
                    use core::ffi::c_void;
                    use core::mem::size_of;
                    use windows_sys::Win32::Graphics::Dwm::{
                        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
                        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
                    };

                    let corner: i32 = DWMWCP_ROUND;
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                        &corner as *const i32 as *const c_void,
                        size_of::<i32>() as u32,
                    );

                    let dark: i32 = if dark_mode { 1 } else { 0 };
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                        &dark as *const i32 as *const c_void,
                        size_of::<i32>() as u32,
                    );

                    // Win32 COLORREF is 0x00BBGGRR
                    let colorref: u32 = ((border_rgb[2] as u32) << 16)
                        | ((border_rgb[1] as u32) << 8)
                        | (border_rgb[0] as u32);
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_BORDER_COLOR as u32,
                        &colorref as *const u32 as *const c_void,
                        size_of::<u32>() as u32,
                    );

                    // Bind embedded resource icon #1 to both Window and WindowClass so Task Manager,
                    // Alt-Tab, Taskbar, and Volume Mixer reliably display the Aerofoil Vane icon.
                    static ICON_SET: std::sync::atomic::AtomicBool =
                        std::sync::atomic::AtomicBool::new(false);
                    if !ICON_SET.swap(true, std::sync::atomic::Ordering::Relaxed) {
                        use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
                        use windows_sys::Win32::UI::WindowsAndMessaging::{
                            LoadImageW, SendMessageW, SetClassLongPtrW, GCLP_HICON, GCLP_HICONSM,
                            ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_SHARED, WM_SETICON,
                        };
                        let hinst = GetModuleHandleW(core::ptr::null());
                        if !hinst.is_null() {
                            let big = LoadImageW(
                                hinst,
                                1usize as *const u16,
                                IMAGE_ICON,
                                32,
                                32,
                                LR_SHARED,
                            );
                            if !big.is_null() {
                                SetClassLongPtrW(hwnd, GCLP_HICON, big as isize);
                                SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, big as isize);
                            }
                            let small = LoadImageW(
                                hinst,
                                1usize as *const u16,
                                IMAGE_ICON,
                                16,
                                16,
                                LR_SHARED,
                            );
                            if !small.is_null() {
                                SetClassLongPtrW(hwnd, GCLP_HICONSM, small as isize);
                                SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, small as isize);
                            }
                        }
                    }
                }
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = dark_mode;
        let _ = border_rgb;
    }
}

/// Strips Windows 11 rounded corners and 1px DWM border during edge-to-edge video fullscreen
/// and ensures any lingering WS_MAXIMIZE constraint is cleared so the window fills the monitor.
pub fn configure_fullscreen_window_frame<W: HasWindowHandle>(parent: &W) {
    #[cfg(windows)]
    if let Ok(wh) = parent.window_handle() {
        if let raw_window_handle::RawWindowHandle::Win32(handle) = wh.as_raw() {
            let hwnd = handle.hwnd.get() as windows_sys::Win32::Foundation::HWND;
            if !hwnd.is_null() {
                unsafe {
                    use core::ffi::c_void;
                    use core::mem::size_of;
                    use windows_sys::Win32::Graphics::Dwm::{
                        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
                        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
                    };
                    use windows_sys::Win32::Graphics::Gdi::{
                        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
                    };
                    use windows_sys::Win32::UI::WindowsAndMessaging::{
                        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_STYLE,
                        SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOZORDER, WS_MAXIMIZE,
                    };

                    let corner: i32 = DWMWCP_DONOTROUND;
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                        &corner as *const i32 as *const c_void,
                        size_of::<i32>() as u32,
                    );
                    let no_border: u32 = DWMWA_COLOR_NONE;
                    let _ = DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_BORDER_COLOR as u32,
                        &no_border as *const u32 as *const c_void,
                        size_of::<u32>() as u32,
                    );
                    let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
                    let stripped = style & !(WS_MAXIMIZE as isize);
                    if stripped != style {
                        SetWindowLongPtrW(hwnd, GWL_STYLE, stripped);
                    }
                    let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
                    if !mon.is_null() {
                        let mut mi: MONITORINFO = core::mem::zeroed();
                        mi.cbSize = size_of::<MONITORINFO>() as u32;
                        if GetMonitorInfoW(mon, &mut mi) != 0 {
                            let mw = mi.rcMonitor.right - mi.rcMonitor.left;
                            let mh = mi.rcMonitor.bottom - mi.rcMonitor.top;
                            let _ = SetWindowPos(
                                hwnd,
                                core::ptr::null_mut(),
                                mi.rcMonitor.left,
                                mi.rcMonitor.top,
                                mw,
                                mh,
                                SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                            );
                        }
                    }
                }
            }
        }
    }
    #[cfg(not(windows))]
    let _ = parent;
}

#[cfg(windows)]
fn apply_dwm_popup_attrs(
    hwnd: windows_sys::Win32::Foundation::HWND,
    dark_mode: bool,
    border_rgb: [u8; 3],
) {
    unsafe {
        use core::ffi::c_void;
        use core::mem::size_of;
        use windows_sys::Win32::Graphics::Dwm::{
            DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
            DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND,
        };

        let corner: i32 = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &corner as *const i32 as *const c_void,
            size_of::<i32>() as u32,
        );

        let dark: i32 = if dark_mode { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            &dark as *const i32 as *const c_void,
            size_of::<i32>() as u32,
        );

        // Win32 COLORREF is 0x00BBGGRR
        let colorref: u32 = ((border_rgb[2] as u32) << 16)
            | ((border_rgb[1] as u32) << 8)
            | (border_rgb[0] as u32);
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR as u32,
            &colorref as *const u32 as *const c_void,
            size_of::<u32>() as u32,
        );

        // Disable Windows 11 DWM open/close translucent wireframe animations on popups
        let no_anim: i32 = 1;
        let _ = DwmSetWindowAttribute(
            hwnd,
            3 /* DWMWA_TRANSITIONS_FORCEDISABLED */,
            &no_anim as *const i32 as *const c_void,
            size_of::<i32>() as u32,
        );
    }
}

pub fn configure_child_popup_frame<W: HasWindowHandle>(
    parent: &W,
    title: &str,
    dark_mode: bool,
    border_rgb: [u8; 3],
) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetWindowTextW, GetWindowThreadProcessId, IsWindow,
        };

        #[repr(C)]
        struct EnumCtx<'a> {
            target_pid: u32,
            target_title: &'a [u16],
            found: HWND,
        }

        unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let ctx = &mut *(lparam as *mut EnumCtx<'_>);
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != ctx.target_pid {
                return 1;
            }
            let mut buf = [0u16; 128];
            let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if len > 0 && &buf[..len as usize] == ctx.target_title {
                ctx.found = hwnd;
                return 0;
            }
            1
        }

        static TITLE_CACHE: OnceLock<Mutex<HashMap<String, (isize, bool, [u8; 3])>>> =
            OnceLock::new();
        let cache = TITLE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        let desired = (dark_mode, border_rgb);

        if let Ok(mut guard) = cache.lock() {
            if let Some(&(hwnd_raw, d, b)) = guard.get(title) {
                let hwnd = hwnd_raw as HWND;
                if !hwnd.is_null() && unsafe { IsWindow(hwnd) } != 0 {
                    if (d, b) != desired {
                        apply_dwm_popup_attrs(hwnd, dark_mode, border_rgb);
                        guard.insert(title.to_string(), (hwnd_raw, dark_mode, border_rgb));
                    }
                    return;
                }
                guard.remove(title);
            }
        }

        let mut target_pid: u32 = 0;
        if let Ok(wh) = parent.window_handle() {
            if let raw_window_handle::RawWindowHandle::Win32(handle) = wh.as_raw() {
                let parent_hwnd = handle.hwnd.get() as HWND;
                if !parent_hwnd.is_null() {
                    unsafe {
                        GetWindowThreadProcessId(parent_hwnd, &mut target_pid);
                    }
                }
            }
        }
        if target_pid == 0 {
            return;
        }

        // Fast O(1) FindWindowW lookup before falling back to EnumWindows (keeps context menus snappy).
        let title_w_null: Vec<u16> = title.encode_utf16().chain(core::iter::once(0)).collect();
        let fast_hwnd = unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW(
                core::ptr::null(),
                title_w_null.as_ptr(),
            )
        };
        if !fast_hwnd.is_null() {
            let mut found_pid: u32 = 0;
            unsafe {
                GetWindowThreadProcessId(fast_hwnd, &mut found_pid);
            }
            if found_pid == target_pid {
                apply_dwm_popup_attrs(fast_hwnd, dark_mode, border_rgb);
                if let Ok(mut guard) = cache.lock() {
                    guard.insert(title.to_string(), (fast_hwnd as isize, dark_mode, border_rgb));
                }
                return;
            }
        }

        let title_utf16: Vec<u16> = title.encode_utf16().collect();
        let mut ctx = EnumCtx {
            target_pid,
            target_title: &title_utf16,
            found: core::ptr::null_mut(),
        };
        unsafe {
            EnumWindows(Some(enum_cb), &mut ctx as *mut EnumCtx<'_> as LPARAM);
        }
        if ctx.found.is_null() {
            return;
        }

        apply_dwm_popup_attrs(ctx.found, dark_mode, border_rgb);
        if let Ok(mut guard) = cache.lock() {
            guard.insert(title.to_string(), (ctx.found as isize, dark_mode, border_rgb));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (parent, title, dark_mode, border_rgb);
    }
}

/// Removes DWM rounding/borders and clears any 1-bit GDI window region on floating
/// search popups (`Vane Search`, `Vane Quick Search`) so all rounded pill/sheet curves
/// and drop shadows are rendered with razor-smooth GPU anti-aliasing over a captured backdrop.
pub fn configure_borderless_seamless_popup<W: HasWindowHandle>(
    parent: &W,
    title: &str,
    dark_mode: bool,
) {
    #[cfg(windows)]
    {
        use core::ffi::c_void;
        use core::mem::size_of;
        use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
        use windows_sys::Win32::Graphics::Dwm::{
            DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
            DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
        };
        use windows_sys::Win32::Graphics::Gdi::SetWindowRgn;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            EnumWindows, FindWindowW, GetWindowLongPtrW, GetWindowTextW, GetWindowThreadProcessId,
            IsWindow, SetWindowLongPtrW, SetWindowPos, GWL_STYLE, SWP_FRAMECHANGED,
            SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_BORDER, WS_CAPTION,
            WS_DLGFRAME, WS_POPUP, WS_SYSMENU, WS_THICKFRAME, WS_VISIBLE,
        };

        #[repr(C)]
        struct EnumCtx<'a> {
            target_pid: u32,
            target_title: &'a [u16],
            found: HWND,
        }

        unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let ctx = &mut *(lparam as *mut EnumCtx<'_>);
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != ctx.target_pid {
                return 1;
            }
            let mut buf = [0u16; 128];
            let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if len > 0 && &buf[..len as usize] == ctx.target_title {
                ctx.found = hwnd;
                return 0;
            }
            1
        }

        static SEAMLESS_CACHE: OnceLock<Mutex<HashMap<String, (isize, bool)>>> = OnceLock::new();
        let cache = SEAMLESS_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Ok(mut guard) = cache.lock() {
            if let Some(&(hwnd_raw, d)) = guard.get(title) {
                let cand = hwnd_raw as HWND;
                if !cand.is_null() && unsafe { IsWindow(cand) } != 0 {
                    if d == dark_mode {
                        return;
                    }
                    unsafe {
                        let dark: i32 = if dark_mode { 1 } else { 0 };
                        let _ = DwmSetWindowAttribute(
                            cand,
                            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                            &dark as *const i32 as *const c_void,
                            size_of::<i32>() as u32,
                        );
                    }
                    guard.insert(title.to_string(), (hwnd_raw, dark_mode));
                    return;
                }
                guard.remove(title);
            }
        }

        let mut target_pid: u32 = 0;
        if let Ok(wh) = parent.window_handle() {
            if let raw_window_handle::RawWindowHandle::Win32(handle) = wh.as_raw() {
                let parent_hwnd = handle.hwnd.get() as HWND;
                if !parent_hwnd.is_null() {
                    unsafe { GetWindowThreadProcessId(parent_hwnd, &mut target_pid); }
                }
            }
        }
        if target_pid == 0 {
            return;
        }
        let mut hwnd: HWND = core::ptr::null_mut();
        let title_w_null: Vec<u16> = title.encode_utf16().chain(core::iter::once(0)).collect();
        let fast = unsafe { FindWindowW(core::ptr::null(), title_w_null.as_ptr()) };
        if !fast.is_null() {
            let mut found_pid: u32 = 0;
            unsafe { GetWindowThreadProcessId(fast, &mut found_pid); }
            if found_pid == target_pid {
                hwnd = fast;
            }
        }
        if hwnd.is_null() {
            let title_utf16: Vec<u16> = title.encode_utf16().collect();
            let mut ectx = EnumCtx { target_pid, target_title: &title_utf16, found: core::ptr::null_mut() };
            unsafe { EnumWindows(Some(enum_cb), &mut ectx as *mut EnumCtx<'_> as LPARAM); }
            hwnd = ectx.found;
        }
        if hwnd.is_null() {
            return;
        }

        unsafe {
            let corner: i32 = DWMWCP_DONOTROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                &corner as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            );
            let no_border: u32 = DWMWA_COLOR_NONE;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR as u32,
                &no_border as *const u32 as *const c_void,
                size_of::<u32>() as u32,
            );
            let dark: i32 = if dark_mode { 1 } else { 0 };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                &dark as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            );
            let no_anim: i32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                3 /* DWMWA_TRANSITIONS_FORCEDISABLED */,
                &no_anim as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            );
            let ncrp_disabled: i32 = 1; // DWMNCRP_DISABLED
            let _ = DwmSetWindowAttribute(
                hwnd,
                2 /* DWMWA_NCRENDERING_POLICY */,
                &ncrp_disabled as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            );
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let clean_style = (style
                & !((WS_CAPTION | WS_THICKFRAME | WS_BORDER | WS_DLGFRAME | WS_SYSMENU) as isize))
                | ((WS_POPUP | WS_VISIBLE) as isize);
            if clean_style != style {
                SetWindowLongPtrW(hwnd, GWL_STYLE, clean_style);
                let _ = SetWindowPos(
                    hwnd,
                    core::ptr::null_mut(),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }
            // Explicitly clear any 1-bit GDI pixel clipping region so GPU AA curves render smoothly.
            let _ = SetWindowRgn(hwnd, core::ptr::null_mut(), 1);
        }
        if let Ok(mut guard) = cache.lock() {
            guard.insert(title.to_string(), (hwnd as isize, dark_mode));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (parent, title, dark_mode);
    }
}

/// Applies true physical capsule-pill + optional detached-sheet HWND region clipping
/// on opaque WGL popups (`Vane Search`, `Vane Quick Search`) so zero square corners
/// ever leak outside the capsule pill or inside the gap between pill and sheet.
#[allow(clippy::too_many_arguments)]
pub fn configure_capsule_popup_region<W: HasWindowHandle>(
    parent: &W,
    title: &str,
    dark_mode: bool,
    width_px: i32,
    height_px: i32,
    pill_h_px: i32,
    gap_px: i32,
    sheet_h_px: i32,
    sheet_radius_px: i32,
) {
    #[cfg(windows)]
    {
        use core::ffi::c_void;
        use core::mem::size_of;
        use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
        use windows_sys::Win32::Graphics::Dwm::{
            DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
            DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
        };
        use windows_sys::Win32::Graphics::Gdi::{
            CombineRgn, CreateRoundRectRgn, DeleteObject, SetWindowRgn, RGN_OR,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            EnumWindows, FindWindowW, GetWindowTextW, GetWindowThreadProcessId, IsWindow,
        };

        #[repr(C)]
        struct EnumCtx<'a> {
            target_pid: u32,
            target_title: &'a [u16],
            found: HWND,
        }

        unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let ctx = &mut *(lparam as *mut EnumCtx<'_>);
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != ctx.target_pid {
                return 1;
            }
            let mut buf = [0u16; 128];
            let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if len > 0 && &buf[..len as usize] == ctx.target_title {
                ctx.found = hwnd;
                return 0;
            }
            1
        }

        type RegionKey = (isize, bool, i32, i32, i32, i32, i32, i32);
        static RGN_CACHE: OnceLock<Mutex<HashMap<String, RegionKey>>> = OnceLock::new();
        let cache = RGN_CACHE.get_or_init(|| Mutex::new(HashMap::new()));

        let w = width_px.max(1);
        let h = height_px.max(1);
        let ph = pill_h_px.clamp(1, h);
        let sh = sheet_h_px.max(0);
        let gap = gap_px.max(0);
        let srad = sheet_radius_px.max(2);

        let mut hwnd: HWND = core::ptr::null_mut();
        if let Ok(guard) = cache.lock() {
            if let Some(&key) = guard.get(title) {
                let cand = key.0 as HWND;
                if !cand.is_null() && unsafe { IsWindow(cand) } != 0 {
                    if key == (key.0, dark_mode, w, h, ph, gap, sh, srad) {
                        return;
                    }
                    hwnd = cand;
                }
            }
        }

        if hwnd.is_null() {
            let mut target_pid: u32 = 0;
            if let Ok(wh) = parent.window_handle() {
                if let raw_window_handle::RawWindowHandle::Win32(handle) = wh.as_raw() {
                    let parent_hwnd = handle.hwnd.get() as HWND;
                    if !parent_hwnd.is_null() {
                        unsafe { GetWindowThreadProcessId(parent_hwnd, &mut target_pid); }
                    }
                }
            }
            if target_pid == 0 {
                return;
            }
            let title_w_null: Vec<u16> = title.encode_utf16().chain(core::iter::once(0)).collect();
            let fast = unsafe { FindWindowW(core::ptr::null(), title_w_null.as_ptr()) };
            if !fast.is_null() {
                let mut found_pid: u32 = 0;
                unsafe { GetWindowThreadProcessId(fast, &mut found_pid); }
                if found_pid == target_pid {
                    hwnd = fast;
                }
            }
            if hwnd.is_null() {
                let title_utf16: Vec<u16> = title.encode_utf16().collect();
                let mut ectx = EnumCtx { target_pid, target_title: &title_utf16, found: core::ptr::null_mut() };
                unsafe { EnumWindows(Some(enum_cb), &mut ectx as *mut EnumCtx<'_> as LPARAM); }
                hwnd = ectx.found;
            }
        }

        if hwnd.is_null() {
            return;
        }

        unsafe {
            let corner: i32 = DWMWCP_DONOTROUND;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                &corner as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            );
            let no_border: u32 = DWMWA_COLOR_NONE;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR as u32,
                &no_border as *const u32 as *const c_void,
                size_of::<u32>() as u32,
            );
            let dark: i32 = if dark_mode { 1 } else { 0 };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                &dark as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            );
            let no_anim: i32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                3 /* DWMWA_TRANSITIONS_FORCEDISABLED */,
                &no_anim as *const i32 as *const c_void,
                size_of::<i32>() as u32,
            );

            let rgn_pill = CreateRoundRectRgn(0, 0, w + 1, ph + 1, ph, ph);
            if !rgn_pill.is_null() {
                if sh > 0 && ph + gap < h {
                    let rgn_sheet = CreateRoundRectRgn(0, ph + gap, w + 1, h + 1, srad * 2, srad * 2);
                    if !rgn_sheet.is_null() {
                        let _ = CombineRgn(rgn_pill, rgn_pill, rgn_sheet, RGN_OR);
                        let _ = DeleteObject(rgn_sheet);
                    }
                }
                let _ = SetWindowRgn(hwnd, rgn_pill, 1);
            }
        }

        if let Ok(mut guard) = cache.lock() {
            guard.insert(title.to_string(), (hwnd as isize, dark_mode, w, h, ph, gap, sh, srad));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (parent, title, dark_mode, width_px, height_px, pill_h_px, gap_px, sheet_h_px, sheet_radius_px);
    }
}

pub fn start_native_window_drag<W: HasWindowHandle>(parent: &W) {
    #[cfg(windows)]
    if let Ok(wh) = parent.window_handle() {
        if let raw_window_handle::RawWindowHandle::Win32(handle) = wh.as_raw() {
            let hwnd = handle.hwnd.get() as windows_sys::Win32::Foundation::HWND;
            if !hwnd.is_null() {
                unsafe {
                    use windows_sys::Win32::Foundation::POINT;
                    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
                        ReleaseCapture, SetFocus,
                    };
                    use windows_sys::Win32::UI::WindowsAndMessaging::{
                        GetCursorPos, SendMessageW, SetForegroundWindow, HTCAPTION, WM_NCLBUTTONDOWN,
                    };
                    let _ = SetForegroundWindow(hwnd);
                    SetFocus(hwnd);
                    ReleaseCapture();
                    let mut pt = POINT { x: 0, y: 0 };
                    let _ = GetCursorPos(&mut pt);
                    let lparam: isize = (((pt.y as u32) << 16) | ((pt.x as u32) & 0xFFFF)) as isize;
                    SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, lparam);
                }
            }
        }
    }
    #[cfg(not(windows))]
    let _ = parent;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeEdge {
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

pub fn start_native_window_resize<W: HasWindowHandle>(parent: &W, edge: ResizeEdge) {
    #[cfg(windows)]
    if let Ok(wh) = parent.window_handle() {
        if let raw_window_handle::RawWindowHandle::Win32(handle) = wh.as_raw() {
            let hwnd = handle.hwnd.get() as windows_sys::Win32::Foundation::HWND;
            if !hwnd.is_null() {
                unsafe {
                    use windows_sys::Win32::Foundation::POINT;
                    use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
                    use windows_sys::Win32::UI::WindowsAndMessaging::{
                        GetCursorPos, PostMessageW, HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTLEFT,
                        HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT, WM_NCLBUTTONDOWN,
                    };
                    let ht = match edge {
                        ResizeEdge::North => HTTOP,
                        ResizeEdge::South => HTBOTTOM,
                        ResizeEdge::East => HTRIGHT,
                        ResizeEdge::West => HTLEFT,
                        ResizeEdge::NorthEast => HTTOPRIGHT,
                        ResizeEdge::NorthWest => HTTOPLEFT,
                        ResizeEdge::SouthEast => HTBOTTOMRIGHT,
                        ResizeEdge::SouthWest => HTBOTTOMLEFT,
                    };
                    let mut pt = POINT { x: 0, y: 0 };
                    let _ = GetCursorPos(&mut pt);
                    let lparam: isize = (((pt.y as u32) << 16) | ((pt.x as u32) & 0xFFFF)) as isize;
                    ReleaseCapture();
                    PostMessageW(hwnd, WM_NCLBUTTONDOWN, ht as usize, lparam);
                }
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = parent;
        let _ = edge;
    }
}

pub fn focus_native_window<W: HasWindowHandle>(parent: &W) {
    #[cfg(windows)]
    if let Ok(wh) = parent.window_handle() {
        if let raw_window_handle::RawWindowHandle::Win32(handle) = wh.as_raw() {
            let hwnd = handle.hwnd.get() as windows_sys::Win32::Foundation::HWND;
            if !hwnd.is_null() {
                unsafe {
                    use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetFocus;
                    SetFocus(hwnd);
                }
            }
        }
    }
    #[cfg(not(windows))]
    let _ = parent;
}

/// Copies enabled extension folders into a staging dir because WebView2 loads
/// every entry in `with_extensions_path`. A sibling `.stamp` file caches the staged
/// manifest list outside `staging_dir` so large extensions (like uBlock Origin Lite)
/// are not re-copied on every tab load or startup.
pub fn sync_active_extensions_dir(
    staging_dir: &Path,
    extensions: &[LoadedExtension],
) -> Result<usize, String> {
    let mut enabled: Vec<&LoadedExtension> = extensions
        .iter()
        .filter(|e| e.enabled && e.path.exists())
        .collect();
    enabled.sort_by(|a, b| a.id.cmp(&b.id));

    let stamp_path = staging_dir.with_extension("stamp");
    let mut stamp = String::new();
    for ext in &enabled {
        stamp.push_str(&format!(
            "{}|{}|{}\n",
            ext.id,
            ext.manifest.version,
            ext.path.display()
        ));
    }

    if staging_dir.exists() {
        if let Ok(existing) = fs::read_to_string(&stamp_path) {
            if existing == stamp {
                return Ok(enabled.len());
            }
        }
        fs::remove_dir_all(staging_dir)
            .map_err(|e| format!("Failed to clear active extensions staging dir: {e}"))?;
    }
    fs::create_dir_all(staging_dir)
        .map_err(|e| format!("Failed to create active extensions staging dir: {e}"))?;

    for ext in &enabled {
        let dest = staging_dir.join(&ext.id);
        copy_dir_recursive(&ext.path, &dest)?;
    }
    if let Some(parent) = stamp_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&stamp_path, stamp);
    Ok(enabled.len())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("mkdir {} failed: {e}", dst.display()))?;
    let entries =
        fs::read_dir(src).map_err(|e| format!("readdir {} failed: {e}", src.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("dir entry error: {e}"))?;
        let file_type = entry
            .file_type()
            .map_err(|e| format!("file_type error: {e}"))?;
        let dest_path = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_recursive(&entry.path(), &dest_path)?;
        } else {
            fs::copy(entry.path(), &dest_path)
                .map_err(|e| format!("copy {} failed: {e}", entry.path().display()))?;
        }
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn set_bounds_sync(view: &WebView, rect: ContentRect) {
    let _ = view.set_bounds(to_wry_rect(rect));
}

#[cfg(target_os = "windows")]
fn wake_and_raise_webview(view: &WebView, rect: ContentRect) {
    let _ = view.set_visible(true);
    let _ = view.set_memory_usage_level(MemoryUsageLevel::Normal);
    set_bounds_sync(view, rect);
    unsafe {
        let controller = view.controller();
        let mut host_hwnd = core::mem::zeroed();
        if controller.ParentWindow(&mut host_hwnd).is_ok() && !host_hwnd.0.is_null() {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                SetWindowPos, HWND_TOP, SWP_NOACTIVATE, SWP_SHOWWINDOW,
            };
            let _ = SetWindowPos(
                host_hwnd.0 as windows_sys::Win32::Foundation::HWND,
                HWND_TOP,
                rect.x,
                rect.y,
                rect.width.max(1),
                rect.height.max(1),
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        let _ = controller.SetIsVisible(true);
        let _ = controller.NotifyParentWindowPositionChanged();
    }
}

#[cfg(not(target_os = "windows"))]
fn wake_and_raise_webview(view: &WebView, rect: ContentRect) {
    let _ = view.set_visible(true);
    let _ = view.set_bounds(to_wry_rect(rect));
}

fn to_wry_rect(rect: ContentRect) -> Rect {
    Rect {
        position: PhysicalPosition::new(rect.x, rect.y).into(),
        size: PhysicalSize::new(rect.width.max(1) as u32, rect.height.max(1) as u32).into(),
    }
}

/// Evaluates JS inside WebView2 with genuine Blink transient user activation
/// (`userGesture: true`) via `ICoreWebView2::CallDevToolsProtocolMethod`.
/// Required for `requestPictureInPicture()` and `AudioContext::resume()` invoked from Rust UI.
#[cfg(target_os = "windows")]
fn eval_with_user_gesture(view: &WebView, expression: &str) -> bool {
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2CallDevToolsProtocolMethodCompletedHandler;
    use windows_core::PCWSTR;

    let params = serde_json::json!({
        "expression": expression,
        "userGesture": true,
        "awaitPromise": false,
        "returnByValue": false,
    })
    .to_string();
    let method_w: Vec<u16> = "Runtime.evaluate\0".encode_utf16().collect();
    let params_w: Vec<u16> = params.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let Ok(core) = view.controller().CoreWebView2() else {
            return false;
        };
        core.CallDevToolsProtocolMethod(
            PCWSTR(method_w.as_ptr()),
            PCWSTR(params_w.as_ptr()),
            Option::<&ICoreWebView2CallDevToolsProtocolMethodCompletedHandler>::None,
        )
        .is_ok()
    }
}

#[cfg(not(target_os = "windows"))]
fn eval_with_user_gesture(_view: &WebView, _expression: &str) -> bool {
    false
}

fn eval_js_gesture_or_fallback(view: &WebView, expression: &str) {
    if !eval_with_user_gesture(view, expression) {
        let _ = view.evaluate_script(expression);
    }
}

fn build_sonic_payload_json(
    boost_pct: u16,
    mode_id: &str,
    eq: &[f32; 10],
    width: u16,
    ambience: u16,
    stage_depth: u16,
    tweeter_air: i8,
    sub_bass: i8,
    lr_balance: i8,
    surround_mask: u8,
    headphone_mode: bool,
) -> String {
    serde_json::json!({
        "boost": boost_pct.clamp(100, 400),
        "mode": mode_id,
        "eq": eq,
        "width": width.clamp(0, 200),
        "ambience": ambience.clamp(0, 100),
        "stageDepth": stage_depth.clamp(0, 100),
        "tweeterAir": tweeter_air.clamp(-12, 12),
        "subBass": sub_bass.clamp(-12, 12),
        "lrBalance": lr_balance.clamp(-100, 100),
        "surroundMask": surround_mask & 0x3F,
        "headphoneMode": headphone_mode,
    })
    .to_string()
}

const MEDIA_BRIDGE_JS: &str = r#"(function(){
  if(window.__vaneMediaHooked) return;
  window.__vaneMediaHooked = true;
  let lastKey = '';
  function getMedia(){
    const pip = document.pictureInPictureElement;
    if(pip && (pip.tagName === 'VIDEO' || pip.tagName === 'AUDIO')) return pip;
    const els = Array.from(document.querySelectorAll('video,audio'));
    let chosen = els.find(e => !e.paused && !e.ended && e.readyState > 1);
    if(!chosen) chosen = els.find(e => e.readyState > 1 && (e.duration > 5 || e.currentTime > 0));
    return chosen || null;
  }
  function getVideo(){
    const pip = document.pictureInPictureElement;
    if(pip && pip.tagName === 'VIDEO') return pip;
    const vids = Array.from(document.querySelectorAll('video'));
    let chosen = vids.find(v => !v.paused && !v.ended && v.readyState > 0);
    if(!chosen) chosen = vids.sort((a,b) => (b.clientWidth*b.clientHeight) - (a.clientWidth*a.clientHeight)).find(v => v.readyState > 0);
    if(chosen){
      try {
        chosen.autoPictureInPicture = true;
        chosen.disablePictureInPicture = false;
        chosen.removeAttribute('disablePictureInPicture');
      } catch(_){}
    }
    return chosen || null;
  }
  function isVisibleControl(el){
    if(!el) return false;
    try {
      if(el.disabled || el.getAttribute('aria-disabled') === 'true') return false;
      const cs = window.getComputedStyle(el);
      if(cs.display === 'none' || cs.visibility === 'hidden' || cs.opacity === '0') return false;
      const r = el.getBoundingClientRect();
      return r.width > 0 && r.height > 0;
    } catch(_){ return false; }
  }
  function bindMediaSessionHandlers(){
    try {
      if(!navigator.mediaSession || typeof navigator.mediaSession.setActionHandler !== 'function') return;
      const safe = function(action, fn){ try { navigator.mediaSession.setActionHandler(action, fn); } catch(_){} };
      safe('enterpictureinpicture', function(){ if(window.__vaneMediaEnterPip) window.__vaneMediaEnterPip(); });
      safe('play', function(){ const m = getMedia(); if(m) m.play().catch(()=>{}); setTimeout(report, 80); });
      safe('pause', function(){ const m = getMedia(); if(m) m.pause(); setTimeout(report, 80); });
      safe('previoustrack', function(){ if(window.__vaneMediaPrev) window.__vaneMediaPrev(); });
      safe('nexttrack', function(){ if(window.__vaneMediaNext) window.__vaneMediaNext(); });
      safe('seekbackward', function(details){
        const m = getMedia();
        const off = (details && isFinite(details.seekOffset)) ? Number(details.seekOffset) : 10;
        if(m){ m.currentTime = Math.max(0, (m.currentTime || 0) - off); setTimeout(report, 80); }
      });
      safe('seekforward', function(details){
        const m = getMedia();
        const off = (details && isFinite(details.seekOffset)) ? Number(details.seekOffset) : 10;
        if(m){
          const lim = (isFinite(m.duration) && m.duration > 0) ? m.duration : ((m.currentTime || 0) + off);
          m.currentTime = Math.min(lim, (m.currentTime || 0) + off);
          setTimeout(report, 80);
        }
      });
      safe('seekto', function(details){
        const m = getMedia();
        if(m && details && isFinite(details.seekTime)){
          if(details.fastSeek && typeof m.fastSeek === 'function'){ m.fastSeek(details.seekTime); }
          else { m.currentTime = Math.max(0, Number(details.seekTime)); }
          setTimeout(report, 80);
        }
      });
    } catch(_){}
  }
  bindMediaSessionHandlers();
  function report(){
    try {
      const m = getMedia();
      const v = getVideo();
      const ms = navigator.mediaSession && navigator.mediaSession.metadata;
      const playing = m ? (!m.paused && !m.ended) : (navigator.mediaSession && navigator.mediaSession.playbackState === 'playing');
      const muted = m ? !!m.muted : false;
      const title = (ms && ms.title) ? String(ms.title) : (document.title || '');
      const artist = (ms && ms.artist) ? String(ms.artist) : '';
      const active = !!(m || ms);
      const hasVideo = !!(v);
      const inPip = !!document.pictureInPictureElement;
      const currentTime = (m && isFinite(m.currentTime)) ? Number(m.currentTime) : 0;
      const duration = (m && isFinite(m.duration)) ? Number(m.duration) : 0;
      if(!active && !lastKey) return;
      const payload = {
        playing: !!playing,
        muted,
        title: title.slice(0,120),
        artist: artist.slice(0,80),
        active,
        hasVideo,
        inPip,
        currentTime: Math.round(currentTime * 10) / 10,
        duration: Math.round(duration * 10) / 10
      };
      const key = JSON.stringify(payload);
      if(key !== lastKey){
        lastKey = key;
        if(window.ipc && window.ipc.postMessage){
          window.ipc.postMessage('vane_media:' + key);
        }
      }
    } catch(_){}
  }
  window.__vaneMediaToggle = function(){
    const m = getMedia();
    if(m){ if(m.paused) m.play().catch(()=>{}); else m.pause(); }
    setTimeout(report, 120);
  };
  window.__vaneMediaMute = function(){
    const m = getMedia();
    if(m){ m.muted = !m.muted; }
    setTimeout(report, 80);
  };
  window.__vaneMediaNext = function(){
    const btn = document.querySelector('.ytp-next-button, [data-testid="control-button-skip-forward"], button[aria-label*="Next" i]');
    const usable = isVisibleControl(btn) && (!btn.classList.contains('ytp-next-button') || (btn.getAttribute('href') && btn.getAttribute('href').length > 1));
    if(usable){ btn.click(); setTimeout(report, 250); return; }
    const m = getMedia();
    if(m){
      const lim = (isFinite(m.duration) && m.duration > 0) ? m.duration : ((m.currentTime || 0) + 10);
      m.currentTime = Math.min(lim, (m.currentTime || 0) + 10);
    }
    setTimeout(report, 100);
  };
  window.__vaneMediaPrev = function(){
    const btn = document.querySelector('.ytp-prev-button, [data-testid="control-button-skip-back"], button[aria-label*="Previous" i]');
    const usable = isVisibleControl(btn) && (!btn.classList.contains('ytp-prev-button') || (btn.getAttribute('href') && btn.getAttribute('href').length > 1));
    if(usable){ btn.click(); setTimeout(report, 250); return; }
    const m = getMedia();
    if(m){ m.currentTime = Math.max(0, (m.currentTime || 0) - 10); }
    setTimeout(report, 100);
  };
  window.__vaneMediaTogglePip = function(){
    try {
      if(document.pictureInPictureElement){
        document.exitPictureInPicture().catch(()=>{});
        setTimeout(report, 150);
        return;
      }
      const v = getVideo();
      if(v && typeof v.requestPictureInPicture === 'function'){
        try { v.disablePictureInPicture = false; v.removeAttribute('disablePictureInPicture'); } catch(_){}
        v.requestPictureInPicture().catch(()=>{});
        setTimeout(report, 200);
      }
    } catch(_){}
  };
  window.__vaneMediaEnterPip = function(){
    try {
      if(document.pictureInPictureElement) return;
      const v = getVideo();
      if(v && v.readyState > 0 && typeof v.requestPictureInPicture === 'function'){
        try { v.autoPictureInPicture = true; v.disablePictureInPicture = false; v.removeAttribute('disablePictureInPicture'); } catch(_){}
        const tryReq = function(retry){
          try {
            const p = v.requestPictureInPicture();
            if(p && typeof p.then === 'function'){
              p.then(function(){ setTimeout(report, 60); }).catch(function(){
                if(retry && !v.paused && !document.pictureInPictureElement){
                  setTimeout(function(){ tryReq(false); }, 200);
                }
              });
            }
          } catch(_){}
        };
        tryReq(true);
        setTimeout(report, 200);
      }
    } catch(_){}
  };
  window.__vaneMediaExitPip = function(){
    try {
      if(document.pictureInPictureElement){
        document.exitPictureInPicture().catch(()=>{});
        setTimeout(report, 150);
      }
    } catch(_){}
  };

  // vEngine Acoustics: 10-band EQ + 400% Preamp + 3-Way Active Speaker Crossover (Subwoofer / HRTF Binaural Vocal Stage / Tweeter Air) + Natural Damped Early-Reflection Convolver + Mastering Limiter
  const SONIC_FREQS = [32, 64, 125, 250, 500, 1000, 2000, 4000, 8000, 16000];
  let vaneAudioCtx = null;
  const _initSonic = (window.__vaneInitialSonic && typeof window.__vaneInitialSonic === 'object') ? window.__vaneInitialSonic : null;
  let vaneAudioCfg = {
    boost: _initSonic ? (Number(_initSonic.boost) || 100) : 100,
    mode: _initSonic ? String(_initSonic.mode || 'off') : 'off',
    eq: (_initSonic && Array.isArray(_initSonic.eq) && _initSonic.eq.length === 10) ? _initSonic.eq : [0,0,0,0,0,0,0,0,0,0],
    width: _initSonic ? Number(_initSonic.width ?? 100) : 100,
    ambience: _initSonic ? Number(_initSonic.ambience ?? 0) : 0,
    stageDepth: _initSonic ? Number(_initSonic.stageDepth ?? 55) : 55,
    tweeterAir: _initSonic ? Number(_initSonic.tweeterAir ?? 0) : 0,
    subBass: _initSonic ? Number(_initSonic.subBass ?? 0) : 0,
    lrBalance: _initSonic ? Number(_initSonic.lrBalance ?? 0) : 0,
    surroundMask: (_initSonic && Number.isFinite(Number(_initSonic.surroundMask))) ? (Number(_initSonic.surroundMask) & 63) : 63,
    headphoneMode: _initSonic ? (_initSonic.headphoneMode !== false) : true
  };
  let vaneSonicAnalyser = null;
  const vaneImpulseCache = {};
  const vaneNodeMap = new WeakMap();
  const vaneTrackedMedia = new Set();
  const vaneCorsAllowed = new Map();
  const vaneCorsPending = new Set();
  function trackMediaEl(el){
    if(el && (el.tagName === 'VIDEO' || el.tagName === 'AUDIO')) vaneTrackedMedia.add(el);
  }
  function getFastMediaEls(){
    const out = [];
    try {
      document.querySelectorAll('video,audio').forEach(function(m){
        trackMediaEl(m);
        if(!out.includes(m)) out.push(m);
      });
    } catch(_){}
    vaneTrackedMedia.forEach(function(m){
      if(!out.includes(m)) out.push(m);
    });
    return out;
  }
  function collectAllMediaEls(root, out){
    try {
      const scope = root || document;
      if(scope.querySelectorAll){
        scope.querySelectorAll('video,audio').forEach(function(m){
          trackMediaEl(m);
          if(!out.includes(m)) out.push(m);
        });
        scope.querySelectorAll('*').forEach(function(node){
          if(node.shadowRoot) collectAllMediaEls(node.shadowRoot, out);
        });
      }
    } catch(_){}
    if(!root){
      vaneTrackedMedia.forEach(function(m){
        if(!out.includes(m)) out.push(m);
      });
    }
    return out;
  }
  function getAllMediaEls(){
    const out = [];
    collectAllMediaEls(null, out);
    return out;
  }
  let vaneTimeBuf = null;
  let vaneFreqBuf = null;
  let vaneLastShadowScan = 0;
  // Discover detached new Audio(...) elements (streaming audio, web radio, web games)
  try {
    const OrigAudio = window.Audio;
    if(OrigAudio && !OrigAudio.__vaneWrapped){
      const WrappedAudio = function(src){
        const a = (arguments.length > 0) ? new OrigAudio(src) : new OrigAudio();
        trackMediaEl(a);
        try { if(!isCurrentSonicFlat()) setTimeout(function(){ applyAudioEnhanceToEl(a); }, 40); } catch(_){}
        return a;
      };
      WrappedAudio.prototype = OrigAudio.prototype;
      WrappedAudio.__vaneWrapped = true;
      window.Audio = WrappedAudio;
    }
    if(window.HTMLMediaElement && !HTMLMediaElement.prototype.play.__vaneWrapped){
      const origPlay = HTMLMediaElement.prototype.play;
      const wrappedPlay = function(){
        trackMediaEl(this);
        try { if(!isCurrentSonicFlat()) applyAudioEnhanceToEl(this); } catch(_){}
        return origPlay.apply(this, arguments);
      };
      wrappedPlay.__vaneWrapped = true;
      HTMLMediaElement.prototype.play = wrappedPlay;
    }
  } catch(_){}
  function resolveMediaSrc(el){
    try {
      const direct = el.currentSrc || el.getAttribute('src') || '';
      if(direct) return direct;
      const s = el.querySelector && el.querySelector('source[src]');
      return s ? (s.getAttribute('src') || '') : '';
    } catch(_){ return ''; }
  }
  function probeCorsForOrigin(src, origin){
    if(vaneCorsAllowed.has(origin) || vaneCorsPending.has(origin)) return;
    vaneCorsPending.add(origin);
    fetch(src, { method: 'HEAD', mode: 'cors', credentials: 'omit' })
      .then(function(r){
        const ok = !!r.ok;
        vaneCorsAllowed.set(origin, ok);
        if(ok && !isCurrentSonicFlat()){
          getAllMediaEls().forEach(function(m){
            if(!m.paused && !m.ended && !vaneNodeMap.has(m)) applyAudioEnhanceToEl(m);
          });
        }
      })
      .catch(function(){ vaneCorsAllowed.set(origin, false); })
      .finally(function(){ vaneCorsPending.delete(origin); });
  }
  function canAttachMediaEl(el){
    try {
      const src = resolveMediaSrc(el);
      if(!src) return false;
      if(src.startsWith('blob:') || src.startsWith('data:') || src.startsWith('mediastream:')) return true;
      if(el.crossOrigin) return true;
      const u = new URL(src, location.href);
      if(u.origin === location.origin) return true;
      if(vaneCorsAllowed.has(u.origin)) return vaneCorsAllowed.get(u.origin) === true;
      probeCorsForOrigin(src, u.origin);
      return false;
    } catch(_){
      return false;
    }
  }
  function isCurrentSonicFlat(){
    const boost = Math.max(100, Math.min(400, Number(vaneAudioCfg.boost) || 100));
    const mode = String(vaneAudioCfg.mode || 'off');
    const customEq = Array.isArray(vaneAudioCfg.eq) && vaneAudioCfg.eq.length === 10 ? vaneAudioCfg.eq : null;
    const hasCustomEq = !!(customEq && customEq.some(function(v){ return Math.abs(Number(v) || 0) > 0.05; }));
    const widthPct = Math.max(0, Math.min(200, Number(vaneAudioCfg.width ?? 100)));
    const ambPct = Math.max(0, Math.min(100, Number(vaneAudioCfg.ambience ?? 0)));
    const tweeterAir = Math.max(-12, Math.min(12, Number(vaneAudioCfg.tweeterAir ?? 0)));
    const subBass = Math.max(-12, Math.min(12, Number(vaneAudioCfg.subBass ?? 0)));
    const lrBal = Math.max(-100, Math.min(100, Number(vaneAudioCfg.lrBalance ?? 0)));
    const surroundMask = Number.isFinite(Number(vaneAudioCfg.surroundMask)) ? (Number(vaneAudioCfg.surroundMask) & 63) : 63;
    return boost === 100 && mode === 'off' && !hasCustomEq && widthPct === 100 && ambPct === 0 && tweeterAir === 0 && subBass === 0 && lrBal === 0 && surroundMask === 63;
  }
  function resumeAudioCtx(){
    try {
      if(vaneAudioCtx && vaneAudioCtx.state === 'suspended'){
        vaneAudioCtx.resume().catch(()=>{});
      }
    } catch(_){}
  }
  ['pointerdown','keydown','click','touchstart'].forEach(function(evt){
    document.addEventListener(evt, resumeAudioCtx, { capture: true, passive: true });
  });
  // vEngine Acoustics Studio Mastering DSP: 10-band EQ + 400% Headroom-Managed Preamp + Warm Body + 3.25kHz De-Harsh + Silky 8.5kHz Air + Bit-Exact Orthogonal Mid/Side Stage + Low-Level Binaural ITD Crossfeed + Short Dark-Wood Velvet Room IR + Clean Limiter (ZERO HRTF buzz, ZERO comb summing)
  function buildImpulse(ctx, mode){
    const key = mode === 'concert_hall' ? 'hall' : mode === 'live_stage' ? 'stage' : mode === 'acoustic_lounge' ? 'lounge' : 'cinema';
    if(vaneImpulseCache[key]) return vaneImpulseCache[key];
    const sr = ctx.sampleRate;
    const dur = key === 'hall' ? 0.48 : key === 'stage' ? 0.36 : key === 'lounge' ? 0.24 : 0.30;
    const decay = key === 'hall' ? 3.2 : key === 'stage' ? 3.6 : key === 'lounge' ? 4.2 : 3.8;
    const damp = key === 'hall' ? 0.80 : key === 'stage' ? 0.78 : key === 'lounge' ? 0.84 : 0.80;
    const len = Math.floor(sr * dur);
    const buf = ctx.createBuffer(2, len, sr);
    for(let ch = 0; ch < 2; ch++){
      const d = buf.getChannelData(ch);
      let lp1 = 0, lp2 = 0;
      for(let i = 0; i < len; i++){
        const t = i / len;
        const fadeIn = Math.min(1, i / (sr * 0.012));
        const raw = (Math.random() * 2 - 1) * Math.pow(1 - t, decay) * 0.22 * fadeIn;
        lp1 = lp1 * damp + raw * (1 - damp);
        lp2 = lp2 * damp + lp1 * (1 - damp);
        d[i] = lp2;
      }
    }
    vaneImpulseCache[key] = buf;
    return buf;
  }
  function ensureAudioChain(el){
    if(vaneNodeMap.has(el)) return vaneNodeMap.get(el);
    if(!canAttachMediaEl(el)) return null;
    try {
      const AC = window.AudioContext || window.webkitAudioContext;
      if(!AC) return null;
      if(!vaneAudioCtx){
        vaneAudioCtx = new AC();
        vaneAudioCtx.onstatechange = function(){
          if(vaneAudioCtx && vaneAudioCtx.state === 'running'){
            getFastMediaEls().forEach(function(m){
              applyAudioEnhanceToEl(m);
            });
          }
        };
      }
      resumeAudioCtx();
      // Never attach createMediaElementSource while AudioContext is suspended (prevents silent autoplay)
      if(vaneAudioCtx.state !== 'running') return null;

      const src = vaneAudioCtx.createMediaElementSource(el);
      const subsonicHp = vaneAudioCtx.createBiquadFilter();
      subsonicHp.type = 'highpass';
      subsonicHp.frequency.value = 24;
      subsonicHp.Q.value = 0.707;
      const gain = vaneAudioCtx.createGain();
      gain.gain.value = 1.0;

      const bands = SONIC_FREQS.map(function(freq, idx){
        const f = vaneAudioCtx.createBiquadFilter();
        f.type = idx === 0 ? 'lowshelf' : (idx === SONIC_FREQS.length - 1 ? 'highshelf' : 'peaking');
        f.frequency.value = freq;
        f.Q.value = 1.0;
        f.gain.value = 0;
        return f;
      });

      // Serial phase-coherent tone shaping (warmBody, serial subShelf, deHarsh, tweeterShelf)
      const warmBody = vaneAudioCtx.createBiquadFilter(); warmBody.type = 'lowshelf'; warmBody.frequency.value = 140; warmBody.gain.value = 0;
      const subShelf = vaneAudioCtx.createBiquadFilter(); subShelf.type = 'lowshelf'; subShelf.frequency.value = 85; subShelf.gain.value = 0;
      const deHarsh = vaneAudioCtx.createBiquadFilter(); deHarsh.type = 'peaking'; deHarsh.frequency.value = 3250; deHarsh.Q.value = 1.2; deHarsh.gain.value = 0;
      const tweeterShelf = vaneAudioCtx.createBiquadFilter(); tweeterShelf.type = 'highshelf'; tweeterShelf.frequency.value = 8500; tweeterShelf.gain.value = 0;

      // Bit-exact orthogonal zero-latency Mid/Side stereo stage
      const split = vaneAudioCtx.createChannelSplitter(2);
      const midL = vaneAudioCtx.createGain(); midL.gain.value = 0.5;
      const midR = vaneAudioCtx.createGain(); midR.gain.value = 0.5;
      const midPresence = vaneAudioCtx.createBiquadFilter(); midPresence.type = 'peaking'; midPresence.frequency.value = 1800; midPresence.Q.value = 0.85; midPresence.gain.value = 0;
      const midOut = vaneAudioCtx.createGain(); midOut.gain.value = 1.0;

      const sideL = vaneAudioCtx.createGain(); sideL.gain.value = 0.5;
      const sideR = vaneAudioCtx.createGain(); sideR.gain.value = -0.5;
      const sideHp = vaneAudioCtx.createBiquadFilter(); sideHp.type = 'highpass'; sideHp.frequency.value = 135; sideHp.Q.value = 0.707;
      const sideOut = vaneAudioCtx.createGain(); sideOut.gain.value = 1.0;
      const sideInv = vaneAudioCtx.createGain(); sideInv.gain.value = -1.0;

      const flTrim = vaneAudioCtx.createGain(); flTrim.gain.value = 1.0;
      const frTrim = vaneAudioCtx.createGain(); frTrim.gain.value = 1.0;
      const msMerge = vaneAudioCtx.createChannelMerger(2);
      const msNorm = vaneAudioCtx.createGain(); msNorm.gain.value = 1.0;

      // Low-level warm binaural ITD crossfeed (380us, 700Hz damped — headphone mode only, unity energy)
      const dryBus = vaneAudioCtx.createGain(); dryBus.gain.value = 1.0;
      const cfSplit = vaneAudioCtx.createChannelSplitter(2);
      const delayL = vaneAudioCtx.createDelay(0.02); delayL.delayTime.value = 0.00038;
      const delayR = vaneAudioCtx.createDelay(0.02); delayR.delayTime.value = 0.00038;
      const cfLpL = vaneAudioCtx.createBiquadFilter(); cfLpL.type = 'lowpass'; cfLpL.frequency.value = 700; cfLpL.Q.value = 0.6;
      const cfLpR = vaneAudioCtx.createBiquadFilter(); cfLpR.type = 'lowpass'; cfLpR.frequency.value = 700; cfLpR.Q.value = 0.6;
      const haasMerge = vaneAudioCtx.createChannelMerger(2);
      const haasWet = vaneAudioCtx.createGain(); haasWet.gain.value = 0.0;

      // Lightweight short dark-wood velvet room convolver
      const conv = vaneAudioCtx.createConvolver();
      conv.buffer = buildImpulse(vaneAudioCtx, 'live_stage');
      const ambWet = vaneAudioCtx.createGain(); ambWet.gain.value = 0.0;

      // Master L/R Balance + gentle glue compressor + true-peak safety limiter
      const balance = vaneAudioCtx.createStereoPanner ? vaneAudioCtx.createStereoPanner() : vaneAudioCtx.createGain();
      const glueComp = vaneAudioCtx.createDynamicsCompressor();
      glueComp.threshold.value = -10.0;
      glueComp.knee.value = 24;
      glueComp.ratio.value = 2.0;
      glueComp.attack.value = 0.015;
      glueComp.release.value = 0.18;
      const limiter = vaneAudioCtx.createDynamicsCompressor();
      limiter.threshold.value = -1.0;
      limiter.knee.value = 4;
      limiter.ratio.value = 12;
      limiter.attack.value = 0.003;
      limiter.release.value = 0.12;

      const analyser = vaneAudioCtx.createAnalyser();
      analyser.fftSize = 256;
      analyser.smoothingTimeConstant = 0.78;
      vaneSonicAnalyser = analyser;

      // Serial tone chain
      src.connect(subsonicHp);
      subsonicHp.connect(gain);
      let head = gain;
      bands.forEach(function(b){ head.connect(b); head = b; });
      head.connect(warmBody);
      warmBody.connect(subShelf);
      subShelf.connect(deHarsh);
      deHarsh.connect(tweeterShelf);

      // Orthogonal Mid/Side encode -> process -> decode (mathematically bit-exact unity at default!)
      tweeterShelf.connect(split);
      split.connect(midL, 0); split.connect(midR, 1);
      midL.connect(midPresence); midR.connect(midPresence);
      midPresence.connect(midOut);
      midOut.connect(flTrim);
      midOut.connect(frTrim);

      split.connect(sideL, 0); split.connect(sideR, 1);
      sideL.connect(sideHp); sideR.connect(sideHp);
      sideHp.connect(sideOut);
      sideOut.connect(flTrim);
      sideOut.connect(sideInv);
      sideInv.connect(frTrim);

      flTrim.connect(msMerge, 0, 0);
      frTrim.connect(msMerge, 0, 1);
      msMerge.connect(msNorm);

      // Dry + low-level binaural crossfeed (energy-normalized)
      msNorm.connect(dryBus);
      dryBus.connect(balance);

      msNorm.connect(cfSplit);
      cfSplit.connect(delayL, 0); cfSplit.connect(delayR, 1);
      delayL.connect(cfLpL); delayR.connect(cfLpR);
      cfLpL.connect(haasMerge, 0, 1); cfLpR.connect(haasMerge, 0, 0);
      haasMerge.connect(haasWet);
      haasWet.connect(balance);

      // Subtle short room ambience
      msNorm.connect(conv);
      conv.connect(ambWet);
      ambWet.connect(balance);

      balance.connect(glueComp);
      glueComp.connect(limiter);
      limiter.connect(analyser);
      analyser.connect(vaneAudioCtx.destination);

      const chain = {
        gain, subsonicHp, bands, warmBody, subShelf, deHarsh, tweeterShelf,
        midPresence, midOut, sideOut, flTrim, frTrim, msNorm,
        dryBus, haasWet, conv, ambWet, balance, glueComp, limiter, lastMode: ''
      };
      vaneNodeMap.set(el, chain);
      return chain;
    } catch(_){
      return null;
    }
  }
  function presetEqFor(mode){
    if(mode === 'spatial_3d') return [2.5, 2.0, 0.8, -0.8, 0.0, 0.8, 1.5, 2.0, 2.2, 1.8];
    if(mode === 'concert_hall') return [2.0, 1.6, 0.8, 0.2, 0.0, 0.8, 1.4, 1.8, 2.0, 1.5];
    if(mode === 'studio_clarity') return [-1.2, -0.8, -0.4, 0.0, 1.0, 2.0, 2.6, 2.2, 1.6, 1.2];
    if(mode === 'live_stage') return [2.4, 1.8, 0.6, -0.6, 0.6, 1.4, 2.0, 2.2, 2.2, 1.6];
    if(mode === 'bass_boost') return [4.5, 3.8, 2.2, 0.8, 0.0, -0.5, 0.3, 0.8, 1.0, 0.8];
    if(mode === 'acoustic_lounge') return [1.6, 1.2, 0.8, 0.8, 0.6, 1.2, 1.6, 1.2, 0.8, 0.6];
    if(mode === 'night_mode') return [-1.5, 0.0, 0.8, 1.4, 1.8, 1.8, 1.0, 0.0, -0.8, -1.5];
    return [0,0,0,0,0,0,0,0,0,0];
  }
  function applyAudioEnhanceToEl(el){
    const boost = Math.max(100, Math.min(400, Number(vaneAudioCfg.boost) || 100));
    const mode = String(vaneAudioCfg.mode || 'off');
    const customEq = Array.isArray(vaneAudioCfg.eq) && vaneAudioCfg.eq.length === 10 ? vaneAudioCfg.eq : null;
    const hasCustomEq = !!(customEq && customEq.some(function(v){ return Math.abs(Number(v) || 0) > 0.05; }));
    const widthPct = Math.max(0, Math.min(200, Number(vaneAudioCfg.width ?? 100)));
    const ambPct = Math.max(0, Math.min(100, Number(vaneAudioCfg.ambience ?? 0)));
    const stageDepth = Math.max(0, Math.min(100, Number(vaneAudioCfg.stageDepth ?? 55)));
    const tweeterAir = Math.max(-12, Math.min(12, Number(vaneAudioCfg.tweeterAir ?? 0)));
    const subBass = Math.max(-12, Math.min(12, Number(vaneAudioCfg.subBass ?? 0)));
    const lrBal = Math.max(-100, Math.min(100, Number(vaneAudioCfg.lrBalance ?? 0)));
    const surroundMask = Number.isFinite(Number(vaneAudioCfg.surroundMask)) ? (Number(vaneAudioCfg.surroundMask) & 63) : 63;
    const headphoneMode = vaneAudioCfg.headphoneMode !== false;
    const chFL = (surroundMask & 1) !== 0 ? 1.0 : 0.0;
    const chFR = (surroundMask & 2) !== 0 ? 1.0 : 0.0;
    const chC  = (surroundMask & 4) !== 0 ? 1.0 : 0.0;
    const chSUB = (surroundMask & 8) !== 0 ? 1.0 : 0.0;
    const chSL = (surroundMask & 16) !== 0 ? 1.0 : 0.0;
    const chSR = (surroundMask & 32) !== 0 ? 1.0 : 0.0;
    const isFlat = boost === 100 && mode === 'off' && !hasCustomEq && widthPct === 100 && ambPct === 0 && tweeterAir === 0 && subBass === 0 && lrBal === 0 && surroundMask === 63;
    if(isFlat && !vaneNodeMap.has(el)) return;
    const chain = ensureAudioChain(el);
    if(!chain || !vaneAudioCtx) return;
    resumeAudioCtx();
    const now = vaneAudioCtx.currentTime;
    const smooth = 0.06;
    if(isFlat){
      chain.gain.gain.setTargetAtTime(1.0, now, smooth);
      chain.bands.forEach(function(b){ b.gain.setTargetAtTime(0.0, now, smooth); });
      chain.warmBody.gain.setTargetAtTime(0.0, now, smooth);
      chain.subShelf.gain.setTargetAtTime(0.0, now, smooth);
      chain.deHarsh.gain.setTargetAtTime(0.0, now, smooth);
      chain.tweeterShelf.gain.setTargetAtTime(0.0, now, smooth);
      chain.midPresence.gain.setTargetAtTime(0.0, now, smooth);
      chain.midOut.gain.setTargetAtTime(1.0, now, smooth);
      chain.sideOut.gain.setTargetAtTime(1.0, now, smooth);
      chain.flTrim.gain.setTargetAtTime(1.0, now, smooth);
      chain.frTrim.gain.setTargetAtTime(1.0, now, smooth);
      chain.msNorm.gain.setTargetAtTime(1.0, now, smooth);
      chain.dryBus.gain.setTargetAtTime(1.0, now, smooth);
      chain.haasWet.gain.setTargetAtTime(0.0, now, smooth);
      chain.ambWet.gain.setTargetAtTime(0.0, now, smooth);
      chain.glueComp.threshold.setTargetAtTime(-10.0, now, smooth);
      chain.limiter.threshold.setTargetAtTime(-1.0, now, smooth);
      if(chain.balance && chain.balance.pan){ chain.balance.pan.setTargetAtTime(0.0, now, smooth); }
      return;
    }

    const eqVals = (hasCustomEq || mode === 'custom') && customEq ? customEq : presetEqFor(mode);
    let maxEqPos = 0.0;
    chain.bands.forEach(function(b, i){
      const g = Math.max(-10, Math.min(8, Number(eqVals[i]) || 0));
      if(g > maxEqPos) maxEqPos = g;
      b.gain.setTargetAtTime(g, now, smooth);
    });
    const clampedAir = Math.max(-6, Math.min(6, tweeterAir));
    const subGainDb = chSUB === 0 ? -4.5 : Math.max(-6, Math.min(4.5, subBass * 0.55));
    const bodyGain = (mode === 'off') ? 0.0 : (mode === 'bass_boost' ? 1.2 : 0.8);
    const dhGain = ((mode === 'off') ? 0.0 : -1.2) - (boost > 180 ? Math.min(1.2, (boost - 180.0) * 0.005) : 0.0);

    chain.warmBody.gain.setTargetAtTime(bodyGain, now, smooth);
    chain.subShelf.gain.setTargetAtTime(subGainDb, now, smooth);
    chain.deHarsh.gain.setTargetAtTime(dhGain, now, smooth);
    chain.tweeterShelf.gain.setTargetAtTime(clampedAir, now, smooth);

    // Automatic headroom compensation so positive EQ/Bass/Sub peaks never clip into buzz
    const peakDb = Math.max(0.0, maxEqPos * 0.55) + Math.max(0.0, subGainDb * 0.35) + Math.max(0.0, clampedAir * 0.25) + bodyGain * 0.3;
    const headroomComp = Math.pow(10, -Math.min(5.0, peakDb) / 20.0);
    chain.gain.gain.setTargetAtTime((boost / 100.0) * headroomComp, now, 0.05);

    if(chain.balance && chain.balance.pan){
      chain.balance.pan.setTargetAtTime(lrBal / 100.0, now, smooth);
    }
    if(chain.lastMode !== mode){
      chain.conv.buffer = buildImpulse(vaneAudioCtx, mode);
      chain.lastMode = mode;
    }

    let presetWidth = 1.0, wet = 0.0, ambBase = 0.0, vocPres = 0.0;
    chain.glueComp.threshold.setTargetAtTime(-10.0, now, smooth);
    if(mode === 'spatial_3d'){ presetWidth = 1.28; wet = 0.08; ambBase = 0.09; vocPres = 0.7; }
    else if(mode === 'concert_hall'){ presetWidth = 1.32; wet = 0.09; ambBase = 0.14; vocPres = 0.6; }
    else if(mode === 'live_stage'){ presetWidth = 1.25; wet = 0.07; ambBase = 0.11; vocPres = 0.9; }
    else if(mode === 'acoustic_lounge'){ presetWidth = 1.12; wet = 0.05; ambBase = 0.07; vocPres = 0.5; }
    else if(mode === 'studio_clarity'){ presetWidth = 1.06; wet = 0.03; ambBase = 0.0; vocPres = 1.0; }
    else if(mode === 'bass_boost'){ presetWidth = 1.05; wet = 0.0; ambBase = 0.0; }
    else if(mode === 'night_mode'){ presetWidth = 1.0; wet = 0.0; ambBase = 0.0; chain.glueComp.threshold.setTargetAtTime(-18.0, now, smooth); vocPres = 0.8; }

    const userWidth = widthPct / 100.0;
    const depthFocus = 0.92 + (stageDepth / 100.0) * 0.16;
    const midG = chC * depthFocus;
    const sideG = Math.max(0.0, Math.min(1.45, presetWidth * userWidth));
    const normG = 1.0 / Math.max(1.0, Math.sqrt(0.5 * (midG * midG + sideG * sideG)));

    chain.midPresence.gain.setTargetAtTime(vocPres, now, smooth);
    chain.midOut.gain.setTargetAtTime(midG, now, smooth);
    chain.sideOut.gain.setTargetAtTime(sideG, now, smooth);
    chain.flTrim.gain.setTargetAtTime(chFL, now, smooth);
    chain.frTrim.gain.setTargetAtTime(chFR, now, smooth);
    chain.msNorm.gain.setTargetAtTime(normG, now, smooth);

    const effWet = headphoneMode ? Math.max(0.0, Math.min(0.10, wet)) : 0.0;
    const rearMask = (chSL + chSR) * 0.5;
    const effAmb = Math.max(0.0, Math.min(0.16, Math.max(ambBase, ambPct / 100.0 * 0.16) * rearMask));
    chain.dryBus.gain.setTargetAtTime(1.0 - effWet, now, smooth);
    chain.haasWet.gain.setTargetAtTime(effWet, now, smooth);
    chain.ambWet.gain.setTargetAtTime(effAmb, now, smooth);
  }
  window.__vaneSetAudioEnhance = function(boostPct, mode){
    vaneAudioCfg.boost = Number(boostPct) || 100;
    vaneAudioCfg.mode = String(mode || 'off');
    resumeAudioCtx();
    getFastMediaEls().forEach(applyAudioEnhanceToEl);
  };
  function broadcastSonicToIframes(cfgObj){
    try {
      document.querySelectorAll('iframe').forEach(function(fr){
        try {
          if(fr.contentWindow) fr.contentWindow.postMessage({ __vaneSonicSync: cfgObj }, '*');
        } catch(_){}
      });
    } catch(_){}
  }
  window.addEventListener('message', function(ev){
    try {
      if(ev && ev.data && ev.data.__vaneSonicSync && typeof ev.data.__vaneSonicSync === 'object'){
        window.__vaneSetSonic(ev.data.__vaneSonicSync);
      }
    } catch(_){}
  }, false);
  window.__vaneSetSonic = function(cfg){
    try {
      const obj = typeof cfg === 'string' ? JSON.parse(cfg) : cfg;
      vaneAudioCfg = {
        boost: Number(obj.boost) || 100,
        mode: String(obj.mode || 'off'),
        eq: Array.isArray(obj.eq) ? obj.eq : [0,0,0,0,0,0,0,0,0,0],
        width: Number(obj.width ?? 100),
        ambience: Number(obj.ambience ?? 0),
        stageDepth: Number(obj.stageDepth ?? 55),
        tweeterAir: Number(obj.tweeterAir ?? 0),
        subBass: Number(obj.subBass ?? 0),
        lrBalance: Number(obj.lrBalance ?? 0),
        surroundMask: Number.isFinite(Number(obj.surroundMask)) ? (Number(obj.surroundMask) & 63) : 63,
        headphoneMode: obj.headphoneMode !== false
      };
      resumeAudioCtx();
      getAllMediaEls().forEach(applyAudioEnhanceToEl);
      broadcastSonicToIframes(vaneAudioCfg);
    } catch(_){}
  };
  setInterval(function(){
    if(!vaneSonicAnalyser) return;
    try {
      const hasPlaying = getFastMediaEls().some(function(m){ return !m.paused && !m.ended; });
      if(!hasPlaying) return;
      const binCount = vaneSonicAnalyser.frequencyBinCount;
      if(!vaneTimeBuf || vaneTimeBuf.length !== binCount) vaneTimeBuf = new Uint8Array(binCount);
      if(!vaneFreqBuf || vaneFreqBuf.length !== binCount) vaneFreqBuf = new Uint8Array(binCount);
      vaneSonicAnalyser.getByteTimeDomainData(vaneTimeBuf);
      let sum = 0;
      for(let i = 0; i < vaneTimeBuf.length; i++){ const v = (vaneTimeBuf[i] - 128) / 128; sum += v * v; }
      const rms = Math.min(1, Math.sqrt(sum / vaneTimeBuf.length) * 3.4);
      vaneSonicAnalyser.getByteFrequencyData(vaneFreqBuf);
      const edges = [0,1,2,3,4,6,8,11,15,20,27,36,48,64,86,120,vaneFreqBuf.length];
      const bands = [];
      for(let b = 0; b < 16; b++){
        const lo = Math.min(edges[b], vaneFreqBuf.length - 1);
        const hi = Math.max(lo + 1, Math.min(edges[b + 1], vaneFreqBuf.length));
        let mx = 0;
        for(let j = lo; j < hi; j++){ if(vaneFreqBuf[j] > mx) mx = vaneFreqBuf[j]; }
        bands.push(Math.min(1, mx / 255).toFixed(2));
      }
      if(window.ipc && window.ipc.postMessage && (rms > 0.010 || bands.some(function(x){ return Number(x) > 0.05; }))){
        window.ipc.postMessage('vane_audio_lvl:' + rms.toFixed(3) + '|' + bands.join(','));
      }
    } catch(_){}
  }, 120);
  ['play','playing','loadeddata'].forEach(function(evName){
    document.addEventListener(evName, function(ev){
      const t = ev.target;
      if(t && (t.tagName === 'VIDEO' || t.tagName === 'AUDIO')) applyAudioEnhanceToEl(t);
    }, true);
  });
  window.__vaneExtractPageContext = function(){
    try {
      const sel = window.getSelection ? String(window.getSelection()).trim() : '';
      const rawText = (document.body && document.body.innerText) ? document.body.innerText : '';
      const compact = rawText.replace(/\s+/g, ' ').trim();
      const snippet = (sel ? ('Selected: ' + sel + '\n\n') : '') + compact.slice(0, 2600);
      const payload = {
        title: String(document.title || '').slice(0, 160),
        url: String(location.href || '').slice(0, 400),
        snippet: snippet.slice(0, 3000)
      };
      if(window.ipc && window.ipc.postMessage){
        window.ipc.postMessage('vane_page_ctx:' + JSON.stringify(payload));
      }
    } catch(_){}
  };
  window.__vaneMediaSeek = function(ratio){
    const m = getMedia();
    if(m && isFinite(m.duration) && m.duration > 0){
      const r = Math.max(0, Math.min(1, Number(ratio) || 0));
      m.currentTime = m.duration * r;
      setTimeout(report, 80);
    }
  };
  ['play','playing','loadedmetadata','loadeddata','canplay','pause','volumechange','ended','enterpictureinpicture','leavepictureinpicture'].forEach(function(evName){
    document.addEventListener(evName, function(ev){
      if(evName === 'enterpictureinpicture'){ bindMediaSessionHandlers(); }
      if(evName === 'leavepictureinpicture'){
        const target = ev && ev.target;
        setTimeout(function(){
          if(target && !target.paused && !target.ended && !document.pictureInPictureElement){
            if(window.ipc && window.ipc.postMessage){
              window.ipc.postMessage('vane_pip_return');
            }
          }
          report();
        }, 60);
        return;
      }
      report();
    }, true);
  });
  let lastFs = false;
  function reportFs(){
    try {
      const fs = !!(document.fullscreenElement || document.webkitFullscreenElement || document.mozFullScreenElement);
      if(fs !== lastFs){
        lastFs = fs;
        if(window.ipc && window.ipc.postMessage){
          window.ipc.postMessage('vane_fs:' + (fs ? '1' : '0'));
        }
      }
    } catch(_){}
  }
  document.addEventListener('fullscreenchange', reportFs, true);
  document.addEventListener('webkitfullscreenchange', reportFs, true);
  document.addEventListener('mozfullscreenchange', reportFs, true);
  setInterval(reportFs, 250);
  setInterval(function(){
    report();
    if(!isCurrentSonicFlat()){
      const fast = getFastMediaEls();
      const nowMs = Date.now();
      const list = (fast.length === 0 && (nowMs - vaneLastShadowScan) > 5000) ? (vaneLastShadowScan = nowMs, getAllMediaEls()) : fast;
      list.forEach(function(m){
        if(!m.paused && !m.ended && !vaneNodeMap.has(m)) applyAudioEnhanceToEl(m);
      });
    }
  }, 1000);
  setInterval(function(){
    try {
      if(window.ipc && window.ipc.postMessage){
        const heapMb = (window.performance && window.performance.memory && window.performance.memory.usedJSHeapSize)
          ? Math.round(window.performance.memory.usedJSHeapSize / 1048576) : 0;
        window.ipc.postMessage('vane_hb:' + heapMb);
      }
    } catch(_){}
  }, 4000);
})();"#;

const DEVTOOLS_BRIDGE_JS: &str = r#"(function(){
  if(window.__vaneDtHooked) return;
  window.__vaneDtHooked = true;
  function send(prefix, obj){
    try {
      if(window.ipc && window.ipc.postMessage){
        window.ipc.postMessage(prefix + JSON.stringify(obj));
      }
    } catch(_){}
  }
  function fmtArgs(args){
    return Array.from(args).map(function(a){
      if(typeof a === 'string') return a;
      try { return JSON.stringify(a); } catch(_) { return String(a); }
    }).join(' ').slice(0, 600);
  }
  ['log','info','warn','error'].forEach(function(lvl){
    const orig = console[lvl];
    console[lvl] = function(){
      send('vane_dt_log:', { level: lvl, text: fmtArgs(arguments) });
      return orig ? orig.apply(console, arguments) : undefined;
    };
  });
  window.addEventListener('error', function(ev){
    send('vane_dt_log:', { level: 'error', text: String(ev.message || 'Script error') + ' @ ' + (ev.lineno || 0) });
  });
  const origFetch = window.fetch;
  if(origFetch){
    window.fetch = function(input, init){
      const t0 = performance.now();
      const url = typeof input === 'string' ? input : (input && input.url ? input.url : '');
      const method = (init && init.method) ? init.method.toUpperCase() : 'GET';
      return origFetch.apply(this, arguments).then(function(res){
        send('vane_dt_net:', { method, url: String(url).slice(0, 260), status: res.status || 0, ms: Math.round(performance.now() - t0) });
        return res;
      }, function(err){
        send('vane_dt_net:', { method, url: String(url).slice(0, 260), status: 0, ms: Math.round(performance.now() - t0) });
        throw err;
      });
    };
  }
  const origOpen = XMLHttpRequest.prototype.open;
  const origSend = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.open = function(m, u){
    this.__vaneM = String(m || 'GET').toUpperCase();
    this.__vaneU = String(u || '').slice(0, 260);
    return origOpen.apply(this, arguments);
  };
  XMLHttpRequest.prototype.send = function(){
    const t0 = performance.now();
    const xhr = this;
    xhr.addEventListener('loadend', function(){
      send('vane_dt_net:', { method: xhr.__vaneM || 'GET', url: xhr.__vaneU || '', status: xhr.status || 0, ms: Math.round(performance.now() - t0) });
    });
    return origSend.apply(this, arguments);
  };
  function walkDom(el, depth, lines){
    if(!el || lines.length > 160 || depth > 7) return;
    if(el.nodeType !== 1) return;
    const indent = '  '.repeat(depth);
    let tag = el.tagName.toLowerCase();
    if(el.id) tag += '#' + el.id;
    if(typeof el.className === 'string' && el.className.trim()){
      tag += '.' + el.className.trim().split(/\s+/).slice(0, 3).join('.');
    }
    const text = el.children.length === 0 ? String(el.textContent || '').trim().slice(0, 48) : '';
    lines.push(indent + '<' + tag + '>' + (text ? ' ' + text : ''));
    for(let i = 0; i < Math.min(el.children.length, 24); i++){
      walkDom(el.children[i], depth + 1, lines);
    }
  }
  window.__vaneDtSnapshot = function(){
    try {
      const lines = [];
      walkDom(document.body || document.documentElement, 0, lines);
      let ls = '';
      try {
        for(let i = 0; i < Math.min(localStorage.length, 40); i++){
          const k = localStorage.key(i);
          ls += k + ' = ' + String(localStorage.getItem(k) || '').slice(0, 90) + '\n';
        }
      } catch(_){}
      const ck = (document.cookie || '').split(';').map(function(x){ return x.trim(); }).filter(Boolean).join('\n');
      const storage = '--- localStorage ---\n' + (ls || '(empty)\n') + '\n--- cookies ---\n' + (ck || '(empty)');
      const source = (document.documentElement ? document.documentElement.outerHTML : '').slice(0, 14000);
      send('vane_dt_snap:', { dom_tree: lines.join('\n'), storage, source });
    } catch(_){}
  };
  window.__vaneDtEval = function(code){
    try {
      const res = (0, eval)(code);
      send('vane_dt_log:', { level: 'info', text: '=> ' + (typeof res === 'string' ? res : JSON.stringify(res)) });
    } catch(err){
      send('vane_dt_log:', { level: 'error', text: String(err) });
    }
  };
  window.__vaneCopyImageUrl = function(url){
    try {
      const img = new Image();
      img.crossOrigin = 'anonymous';
      img.onload = function(){
        try {
          const c = document.createElement('canvas');
          c.width = img.naturalWidth || img.width;
          c.height = img.naturalHeight || img.height;
          c.getContext('2d').drawImage(img, 0, 0);
          const dataUrl = c.toDataURL('image/png');
          const b64 = dataUrl.split(',')[1] || '';
          if(b64 && window.ipc && window.ipc.postMessage){
            window.ipc.postMessage('vane_copy_png:' + b64);
          }
        } catch(_){
          send('vane_dt_log:', { level: 'warn', text: 'Image blocked by CORS for pixel copy.' });
        }
      };
      img.src = url;
    } catch(_){}
  };
})();"#;

const CWS_BRIDGE_JS: &str = r#"(function(){
  const host = (location.hostname || '').toLowerCase();
  if(host !== 'chromewebstore.google.com' && host !== 'chrome.google.com') return;
  if(window.__vaneCwsHooked) return;
  window.__vaneCwsHooked = true;
  function extractId(){
    const segs = (location.pathname || '').split('/').filter(Boolean);
    for(let i = segs.length - 1; i >= 0; i--){
      const s = segs[i].toLowerCase();
      if(s.length === 32 && /^[a-p]{32}$/.test(s)) return s;
    }
    return null;
  }
  function postInstall(id){
    if(window.ipc && window.ipc.postMessage){
      window.ipc.postMessage('vane_cmd:cws_install:' + id);
    }
  }
  function mountBanner(){
    const id = extractId();
    const existing = document.getElementById('vane-cws-bar');
    if(!id){ if(existing) existing.remove(); return; }
    if(existing && existing.getAttribute('data-ext') === id) return;
    if(existing) existing.remove();
    const bar = document.createElement('div');
    bar.id = 'vane-cws-bar';
    bar.setAttribute('data-ext', id);
    bar.style.cssText = 'position:fixed;right:20px;bottom:20px;z-index:2147483647;display:flex;align-items:center;gap:12px;background:#FFFFFF;color:#141821;border:1px solid #D2D7E0;border-radius:14px;padding:10px 14px;box-shadow:0 12px 32px rgba(10,14,24,0.18);font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",system-ui,sans-serif;font-size:13px;';
    bar.innerHTML = '<div style="display:flex;flex-direction:column;gap:2px;"><strong style="font-size:13px;">Install in Vane</strong><span style="font-size:11px;color:#5C6678;">Extension ID: ' + id.slice(0,12) + '…</span></div><button id="vane-cws-btn" type="button" style="border:0;border-radius:9px;background:#2563EB;color:#FFFFFF;font-weight:600;font-size:12.5px;padding:8px 14px;cursor:pointer;">Add to Vane</button>';
    document.body.appendChild(bar);
    const btn = document.getElementById('vane-cws-btn');
    if(btn){
      btn.addEventListener('click', function(){
        btn.textContent = 'Installing…';
        btn.style.background = '#1E40AF';
        postInstall(id);
        setTimeout(function(){ btn.textContent = 'Added — Reload'; }, 2400);
      });
    }
  }
  document.addEventListener('click', function(ev){
    const btn = ev.target && ev.target.closest ? ev.target.closest('button') : null;
    if(!btn) return;
    const txt = (btn.innerText || btn.textContent || '').trim().toLowerCase();
    if(txt === 'add to chrome' || txt === 'add extension' || txt === 'get' || txt === 'switch to chrome'){
      const id = extractId();
      if(id){
        ev.preventDefault();
        ev.stopPropagation();
        postInstall(id);
      }
    }
  }, true);
  setInterval(mountBanner, 900);
  if(document.body) mountBanner();
  else document.addEventListener('DOMContentLoaded', mountBanner);
})();"#;

const CONTEXT_MENU_JS: &str = r#"(function(){
  if(window.__vaneCtxHooked) return;
  window.__vaneCtxHooked = true;
  let lastSiteMenu = { t: 0, x: 0, y: 0 };
  function postCmd(c){
    if(window.ipc && window.ipc.postMessage){
      window.ipc.postMessage('vane_cmd:' + c);
    }
  }
  function readTargetSelection(target){
    try {
      const tag = target && target.tagName ? target.tagName.toLowerCase() : '';
      if(target && (tag === 'input' || tag === 'textarea')){
        const s = Number.isInteger(target.selectionStart) ? target.selectionStart : 0;
        const e = Number.isInteger(target.selectionEnd) ? target.selectionEnd : s;
        window.__vaneCtxSelStart = s;
        window.__vaneCtxSelEnd = e;
        window.__vaneCtxRange = null;
        return typeof target.value === 'string' ? target.value.slice(s, e) : '';
      }
      const selObj = window.getSelection ? window.getSelection() : null;
      window.__vaneCtxRange = (selObj && selObj.rangeCount > 0) ? selObj.getRangeAt(0).cloneRange() : null;
      window.__vaneCtxSelStart = null;
      window.__vaneCtxSelEnd = null;
      return selObj ? selObj.toString() : '';
    } catch(_){ return ''; }
  }
  window.__vaneCtxPaste = function(text){
    try {
      const el = window.__vaneCtxTarget;
      const str = String(text ?? '');
      if(!el) return false;
      const tag = el.tagName ? el.tagName.toLowerCase() : '';
      el.focus();
      if(tag === 'input' || tag === 'textarea'){
        const s = Number.isInteger(window.__vaneCtxSelStart) ? window.__vaneCtxSelStart : (el.selectionStart || 0);
        const e = Number.isInteger(window.__vaneCtxSelEnd) ? window.__vaneCtxSelEnd : (el.selectionEnd || s);
        if(typeof el.setRangeText === 'function'){
          el.setRangeText(str, s, e, 'end');
        } else {
          const v = el.value || '';
          el.value = v.slice(0, s) + str + v.slice(e);
        }
        try {
          el.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertFromPaste', data: str }));
        } catch(_){
          el.dispatchEvent(new Event('input', { bubbles: true }));
        }
        el.dispatchEvent(new Event('change', { bubbles: true }));
        return true;
      }
      if(el.isContentEditable || (el.closest && el.closest('[contenteditable="true"]'))){
        const sel = window.getSelection ? window.getSelection() : null;
        if(sel && window.__vaneCtxRange){
          sel.removeAllRanges();
          sel.addRange(window.__vaneCtxRange);
        }
        if(document.execCommand && document.execCommand('insertText', false, str)){
          return true;
        }
        if(sel && sel.rangeCount > 0){
          const r = sel.getRangeAt(0);
          r.deleteContents();
          const tn = document.createTextNode(str);
          r.insertNode(tn);
          r.setStartAfter(tn);
          r.collapse(true);
          sel.removeAllRanges();
          sel.addRange(r);
          return true;
        }
      }
      return false;
    } catch(_){ return false; }
  };
  window.__vaneCtxCut = function(){
    try {
      const el = window.__vaneCtxTarget;
      if(!el) return false;
      const tag = el.tagName ? el.tagName.toLowerCase() : '';
      el.focus();
      if(tag === 'input' || tag === 'textarea'){
        const s = Number.isInteger(window.__vaneCtxSelStart) ? window.__vaneCtxSelStart : (el.selectionStart || 0);
        const e = Number.isInteger(window.__vaneCtxSelEnd) ? window.__vaneCtxSelEnd : (el.selectionEnd || s);
        if(e > s){
          if(typeof el.setRangeText === 'function'){
            el.setRangeText('', s, e, 'end');
          } else {
            const v = el.value || '';
            el.value = v.slice(0, s) + v.slice(e);
          }
          try {
            el.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'deleteByCut' }));
          } catch(_){
            el.dispatchEvent(new Event('input', { bubbles: true }));
          }
          el.dispatchEvent(new Event('change', { bubbles: true }));
          return true;
        }
        return false;
      }
      if(el.isContentEditable || (el.closest && el.closest('[contenteditable="true"]'))){
        const sel = window.getSelection ? window.getSelection() : null;
        if(sel && window.__vaneCtxRange){
          sel.removeAllRanges();
          sel.addRange(window.__vaneCtxRange);
        }
        return document.execCommand ? document.execCommand('delete', false, null) : false;
      }
      return false;
    } catch(_){ return false; }
  };
  window.__vaneCtxSelectAll = function(){
    try {
      const el = window.__vaneCtxTarget;
      const tag = el && el.tagName ? el.tagName.toLowerCase() : '';
      if(el && (tag === 'input' || tag === 'textarea')){
        el.focus();
        if(typeof el.select === 'function') el.select();
        return true;
      }
      const ce = el && el.isContentEditable ? el : (el && el.closest ? el.closest('[contenteditable="true"]') : null);
      if(ce){
        ce.focus();
        const r = document.createRange();
        r.selectNodeContents(ce);
        const sel = window.getSelection();
        if(sel){ sel.removeAllRanges(); sel.addRange(r); }
        return true;
      }
      return document.execCommand ? document.execCommand('selectAll', false, null) : false;
    } catch(_){ return false; }
  };
  function sendVaneCtx(ev){
    try {
      const target = ev.target;
      window.__vaneCtxTarget = target;
      const link = target && target.closest ? target.closest('a[href]') : null;
      const img = target && target.closest ? target.closest('img[src]') : null;
      const media = target && target.closest ? target.closest('video,audio') : null;
      const sel = readTargetSelection(target);
      const tag = target && target.tagName ? target.tagName.toLowerCase() : '';
      const isEditable = !!(target && (tag === 'input' || tag === 'textarea' || target.isContentEditable || (target.closest && target.closest('[contenteditable="true"]'))));
      const payload = {
        x: Math.round(ev.clientX || 0),
        y: Math.round(ev.clientY || 0),
        linkUrl: link ? (link.href || '') : '',
        imgUrl: img ? (img.currentSrc || img.src || '') : '',
        mediaTag: media && media.tagName ? media.tagName.toLowerCase() : '',
        selectedText: sel.slice(0, 100000),
        isEditable,
        canBack: history.length > 1,
        canForward: false,
        pageUrl: location.href || ''
      };
      if(window.ipc && window.ipc.postMessage){
        window.ipc.postMessage('vane_ctx:' + JSON.stringify(payload));
      }
    } catch(_){}
  }
  // Capture-phase override: Shift+Right-Click or quick double-right-click over a site menu always opens Vane's menu.
  window.addEventListener('contextmenu', function(ev){
    const now = Date.now();
    const dblOverSite = (now - lastSiteMenu.t < 450)
      && Math.abs((ev.clientX || 0) - lastSiteMenu.x) < 18
      && Math.abs((ev.clientY || 0) - lastSiteMenu.y) < 18;
    if(ev.shiftKey || dblOverSite){
      lastSiteMenu.t = 0;
      ev.preventDefault();
      ev.stopImmediatePropagation();
      sendVaneCtx(ev);
    }
  }, true);
  // Bubble-phase adaptive listener: respect custom website context menus (ev.defaultPrevented).
  window.addEventListener('contextmenu', function(ev){
    if(ev.defaultPrevented){
      lastSiteMenu = { t: Date.now(), x: ev.clientX || 0, y: ev.clientY || 0 };
      postCmd('dismiss_popups');
      return;
    }
    ev.preventDefault();
    sendVaneCtx(ev);
  }, false);

  document.addEventListener('mousedown', function(ev){
    if(ev.button !== 2){
      postCmd('dismiss_popups');
    }
  }, true);

  document.addEventListener('keydown', function(ev){
    try {
      if(ev.altKey && !ev.ctrlKey && !ev.shiftKey && (ev.key === 'p' || ev.key === 'P')){
        ev.preventDefault();
        postCmd('toggle_pip');
        return;
      }
      if(ev.ctrlKey && !ev.shiftKey && !ev.altKey && ev.code === 'Space'){
        ev.preventDefault();
        ev.stopPropagation();
        postCmd('quick_search');
        return;
      }
      if(ev.ctrlKey && !ev.altKey && (ev.key === 'k' || ev.key === 'K' || ev.key === 'l' || ev.key === 'L')){
        ev.preventDefault();
        postCmd('focus_search');
        return;
      }
      if(ev.ctrlKey && !ev.shiftKey && !ev.altKey && (ev.key === 't' || ev.key === 'T')){
        ev.preventDefault();
        postCmd('new_tab');
        return;
      }
      if(ev.ctrlKey && ev.shiftKey && !ev.altKey && (ev.key === 't' || ev.key === 'T')){
        ev.preventDefault();
        postCmd('reopen_tab');
        return;
      }
      if(ev.ctrlKey && !ev.shiftKey && !ev.altKey && (ev.key === 'w' || ev.key === 'W')){
        ev.preventDefault();
        postCmd('close_tab');
        return;
      }
      if(ev.ctrlKey && !ev.altKey && ev.key === 'Tab'){
        ev.preventDefault();
        postCmd(ev.shiftKey ? 'prev_tab' : 'next_tab');
        return;
      }
      if(ev.ctrlKey && !ev.shiftKey && !ev.altKey && (ev.key === 'd' || ev.key === 'D')){
        ev.preventDefault();
        postCmd('toggle_bookmark');
        return;
      }
      if(ev.ctrlKey && !ev.shiftKey && !ev.altKey && ev.key >= '1' && ev.key <= '9'){
        ev.preventDefault();
        postCmd('tab_num:' + ev.key);
        return;
      }
      if(ev.key === 'F11'){
        ev.preventDefault();
        postCmd('toggle_max');
        return;
      }
      if(ev.key === 'F12' || (ev.ctrlKey && ev.shiftKey && !ev.altKey && (ev.key === 'i' || ev.key === 'I'))){
        ev.preventDefault();
        postCmd('devtools');
        return;
      }
      if(ev.ctrlKey && ev.altKey && !ev.shiftKey && (ev.key === 'i' || ev.key === 'I')){
        ev.preventDefault();
        postCmd('open_inspector');
        return;
      }
      if(ev.ctrlKey && ev.shiftKey && !ev.altKey && (ev.key === 's' || ev.key === 'S')){
        ev.preventDefault();
        postCmd('open_capture');
        return;
      }
      if(ev.ctrlKey && ev.shiftKey && !ev.altKey && (ev.key === 'm' || ev.key === 'M')){
        ev.preventDefault();
        postCmd('open_song_rec');
        return;
      }
      if(ev.ctrlKey && ev.shiftKey && !ev.altKey && (ev.key === 'e' || ev.key === 'E')){
        ev.preventDefault();
        postCmd('toggle_ext');
        return;
      }
      if(ev.ctrlKey && ev.shiftKey && !ev.altKey && (ev.key === 'n' || ev.key === 'N')){
        ev.preventDefault();
        postCmd('new_private_tab');
        return;
      }
      if(ev.ctrlKey && !ev.shiftKey && !ev.altKey && (ev.key === 's' || ev.key === 'S')){
        ev.preventDefault();
        postCmd('toggle_sidebar');
        return;
      }
      if(ev.ctrlKey && !ev.shiftKey && !ev.altKey && (ev.key === 'h' || ev.key === 'H')){
        ev.preventDefault();
        postCmd('toggle_history');
        return;
      }
      if(ev.ctrlKey && !ev.shiftKey && !ev.altKey && (ev.key === 'j' || ev.key === 'J')){
        ev.preventDefault();
        postCmd('toggle_downloads');
        return;
      }
      if(ev.ctrlKey && !ev.shiftKey && !ev.altKey && ev.key === ','){
        ev.preventDefault();
        postCmd('open_settings_win');
        return;
      }
      if(ev.ctrlKey && !ev.shiftKey && !ev.altKey && ev.key === '\\'){
        ev.preventDefault();
        postCmd('toggle_split');
        return;
      }
      if(ev.ctrlKey && !ev.altKey && (ev.key === '=' || ev.key === '+')){
        ev.preventDefault();
        postCmd('zoom_in');
        return;
      }
      if(ev.ctrlKey && !ev.altKey && ev.key === '-'){
        ev.preventDefault();
        postCmd('zoom_out');
        return;
      }
      if(ev.ctrlKey && !ev.altKey && ev.key === '0'){
        ev.preventDefault();
        postCmd('zoom_reset');
      }
    } catch(_){}
  }, true);

  document.addEventListener('mouseup', function(ev){
    if(ev.button === 3){
      ev.preventDefault();
      postCmd('go_back');
    } else if(ev.button === 4){
      ev.preventDefault();
      postCmd('go_forward');
    }
  }, true);
})();"#;

/// Copies enabled extension folders into a fresh generation subdirectory under
/// `base_staging_dir` so updating/removing extensions on Windows never fails with
/// locked files held by an active WebView2 instance.
pub fn sync_active_extensions_dir_versioned(
    base_staging_dir: &Path,
    extensions: &[LoadedExtension],
) -> Result<(PathBuf, usize), String> {
    let mut enabled: Vec<&LoadedExtension> = extensions
        .iter()
        .filter(|e| e.enabled && e.path.exists())
        .collect();
    enabled.sort_by(|a, b| a.id.cmp(&b.id));

    let stamp_path = base_staging_dir.with_extension("stamp");
    let current_gen_path = base_staging_dir.join("current_gen.txt");
    let mut stamp = String::new();
    for ext in &enabled {
        let mtime = fs::metadata(ext.path.join("manifest.json"))
            .and_then(|m| m.modified())
            .and_then(|t| {
                t.duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))
            })
            .unwrap_or(0);
        stamp.push_str(&format!(
            "{}|{}|{}|{}\n",
            ext.id,
            ext.manifest.version,
            mtime,
            ext.path.display()
        ));
    }

    if let (Ok(existing_stamp), Ok(gen_name)) = (
        fs::read_to_string(&stamp_path),
        fs::read_to_string(&current_gen_path),
    ) {
        let gen_dir = base_staging_dir.join(gen_name.trim());
        if existing_stamp == stamp && gen_dir.exists() {
            return Ok((gen_dir, enabled.len()));
        }
    }

    fs::create_dir_all(base_staging_dir)
        .map_err(|e| format!("Failed to create active extensions staging dir: {e}"))?;
    let epoch_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let gen_name = format!("gen-{epoch_ms}");
    let gen_dir = base_staging_dir.join(&gen_name);
    fs::create_dir_all(&gen_dir)
        .map_err(|e| format!("Failed to create extension generation dir: {e}"))?;

    for ext in &enabled {
        let dest = gen_dir.join(&ext.id);
        copy_dir_recursive(&ext.path, &dest)?;
        let _ = fs::remove_dir_all(dest.join("_metadata"));
    }

    if let Some(parent) = stamp_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(&current_gen_path, &gen_name);
    let _ = fs::write(&stamp_path, stamp);

    // Best-effort cleanup of older unused generations (ignore locked dirs)
    if let Ok(entries) = fs::read_dir(base_staging_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let s = name.to_string_lossy();
            if s.starts_with("gen-") && s != gen_name {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
    }

    Ok((gen_dir, enabled.len()))
}

#[cfg(test)]
fn parse_cdp_target_ws_url(json_body: &str, page_url: &str) -> Option<String> {
    let val: serde_json::Value = serde_json::from_str(json_body).ok()?;
    let arr = val.as_array()?;
    let mut best_match: Option<(usize, String)> = None;
    let target_host = url::Url::parse(page_url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()));

    for item in arr {
        if item.get("type").and_then(|v| v.as_str()) != Some("page") {
            continue;
        }
        let u = item.get("url").and_then(|v| v.as_str()).unwrap_or("");
        if u.starts_with("devtools://") || u.contains("/devtools/inspector.html") {
            continue;
        }
        let Some(ws) = item
            .get("webSocketDebuggerUrl")
            .and_then(|v| v.as_str())
            .filter(|s| s.starts_with("ws://"))
        else {
            continue;
        };
        let score = if u == page_url {
            100
        } else if !u.is_empty() && page_url.starts_with(u) {
            80
        } else if let (Some(th), Some(uh)) = (
            target_host.as_deref(),
            url::Url::parse(u)
                .ok()
                .and_then(|pu| pu.host_str().map(|h| h.to_ascii_lowercase())),
        ) {
            if th == uh {
                60
            } else {
                10
            }
        } else {
            10
        };
        if best_match.as_ref().is_none_or(|(s, _)| score > *s) {
            best_match = Some((score, ws.to_string()));
        }
    }
    best_match.map(|(_, ws)| ws)
}

fn query_cdp_json(port: u16) -> Option<String> {
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpStream};
    use std::time::Duration;

    let addr: SocketAddr = format!("127.0.0.1:{port}").parse().ok()?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(220)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(320)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(220)));
    let req = format!("GET /json HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).ok()?;
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw);
    Some(text.split_once("\r\n\r\n").map(|(_, b)| b).unwrap_or(&text).to_string())
}

#[cfg(target_os = "windows")]
fn find_all_devtools_hwnds() -> HashSet<isize> {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, GetWindowThreadProcessId,
    };

    struct Ctx {
        found: HashSet<isize>,
    }
    unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let ctx = &mut *(lparam as *mut Ctx);
        let mut buf = [0u16; 128];
        let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
        if len > 0 {
            let title = String::from_utf16_lossy(&buf[..len as usize]);
            if title == "DevTools" || title.starts_with("DevTools - ") || title.starts_with("DevTools – ") {
                let mut pid: u32 = 0;
                GetWindowThreadProcessId(hwnd, &mut pid);
                if pid != 0 {
                    ctx.found.insert(hwnd as isize);
                }
            }
        }
        1
    }
    let mut ctx = Ctx {
        found: HashSet::new(),
    };
    unsafe {
        let _ = EnumWindows(Some(cb), &mut ctx as *mut Ctx as LPARAM);
    }
    ctx.found
}

/// Discovers the live `chrome-extension://<id>/dashboard.html` URL for uBlock Origin Lite
/// if WebView2 has loaded it in the background extension target.
fn parse_ubol_extension_dashboard(json_body: &str) -> Option<String> {
    let val: serde_json::Value = serde_json::from_str(json_body).ok()?;
    let arr = val.as_array()?;
    for item in arr {
        let u = item.get("url").and_then(|v| v.as_str()).unwrap_or("");
        let title = item.get("title").and_then(|v| v.as_str()).unwrap_or("").to_ascii_lowercase();
        if u.starts_with("chrome-extension://")
            && (title.contains("ublock") || u.to_ascii_lowercase().contains("ddkjiahejlhfcafbddmgiahcphecmpfh"))
        {
            if let Some(rest) = u.strip_prefix("chrome-extension://") {
                if let Some((ext_id, _)) = rest.split_once('/') {
                    return Some(format!("chrome-extension://{ext_id}/dashboard.html"));
                }
            }
        }
    }
    None
}
/// Applies native Windows 10/11 backdrop materials (`window-vibrancy` crate) safely
/// Applies real-time native Windows 11 DWM backdrop materials (`DWMSBT_TRANSIENTWINDOW` / `DWMSBT_MAINWINDOW`)
/// directly to an `HWND` with full-client `DwmExtendFrameIntoClientArea(-1)` when translucent.
#[cfg(target_os = "windows")]
unsafe fn apply_surface_backdrop_to_hwnd(
    hwnd: windows_sys::Win32::Foundation::HWND,
    style: WindowSurfaceStyle,
    dark_mode: bool,
    accent_rgb: [u8; 3],
) -> bool {
    use core::ffi::c_void;
    use core::mem::size_of;
    use windows_sys::Win32::Graphics::Dwm::{
        DwmEnableBlurBehindWindow, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
        DWMWA_BORDER_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
        DWMWCP_ROUND, DWM_BB_ENABLE, DWM_BLURBEHIND,
    };
    use windows_sys::Win32::Graphics::Gdi::{GetStockObject, BLACK_BRUSH};
    use windows_sys::Win32::UI::Controls::MARGINS;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetClassLongPtrW, SetLayeredWindowAttributes, SetWindowLongPtrW,
        GCLP_HBRBACKGROUND, GWL_EXSTYLE, LWA_ALPHA, WS_EX_LAYERED,
    };

    if hwnd.is_null() {
        return false;
    }

    let corner: i32 = DWMWCP_ROUND;
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_WINDOW_CORNER_PREFERENCE as u32,
        &corner as *const i32 as *const c_void,
        size_of::<i32>() as u32,
    );

    let dark: i32 = if dark_mode { 1 } else { 0 };
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
        &dark as *const i32 as *const c_void,
        size_of::<i32>() as u32,
    );

    // Never apply whole-window WS_EX_LAYERED alpha fade (keeps text/icons razor crisp).
    let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
    if (ex & (WS_EX_LAYERED as isize)) != 0 {
        let _ = SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex & !(WS_EX_LAYERED as isize));
    }

    let translucent = matches!(
        style,
        WindowSurfaceStyle::LiquidGlass | WindowSurfaceStyle::Transparent | WindowSurfaceStyle::Glass
    );

    if translucent {
        // Clear winit's legacy Win7 blur-behind so it never conflicts with Win11 system backdrop.
        let bb = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE,
            fEnable: 0,
            hRgnBlur: core::ptr::null_mut(),
            fTransitionOnMaximized: 0,
        };
        let _ = DwmEnableBlurBehindWindow(hwnd, &bb);

        // Alpha-0 black class brush prevents opaque white flashes during window resize.
        let black_brush = GetStockObject(BLACK_BRUSH);
        if !black_brush.is_null() {
            let _ = SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, black_brush as isize);
        }

        // Extend DWM glass frame across the entire client area so live apps behind alpha < 1 blur in real time.
        let margins = MARGINS {
            cxLeftWidth: -1,
            cxRightWidth: -1,
            cyTopHeight: -1,
            cyBottomHeight: -1,
        };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
    } else {
        let margins = MARGINS {
            cxLeftWidth: 0,
            cxRightWidth: 0,
            cyTopHeight: 0,
            cyBottomHeight: 0,
        };
        let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
    }

    // DWMWA_SYSTEMBACKDROP_TYPE = 38 (Win11 22H2+): 1=None, 2=Mica, 3=Acrylic (live real-time blur!)
    let backdrop: i32 = match style {
        WindowSurfaceStyle::Opaque | WindowSurfaceStyle::MaterialYou => 1,
        WindowSurfaceStyle::Glass => 2,
        WindowSurfaceStyle::Transparent | WindowSurfaceStyle::LiquidGlass => 3,
    };
    let hr = DwmSetWindowAttribute(
        hwnd,
        38,
        &backdrop as *const i32 as *const c_void,
        size_of::<i32>() as u32,
    );

    // Luminous top-lit frame border tuned per surface material
    let b_rgb = match style {
        WindowSurfaceStyle::LiquidGlass => {
            if dark_mode { [66, 78, 102] } else { [224, 232, 244] }
        }
        WindowSurfaceStyle::Glass => {
            if dark_mode { [96, 108, 128] } else { [218, 226, 238] }
        }
        WindowSurfaceStyle::MaterialYou => accent_rgb,
        _ => {
            if dark_mode { [56, 62, 74] } else { [204, 212, 226] }
        }
    };
    let colorref: u32 = ((b_rgb[2] as u32) << 16)
        | ((b_rgb[1] as u32) << 8)
        | (b_rgb[0] as u32);
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_BORDER_COLOR as u32,
        &colorref as *const u32 as *const c_void,
        size_of::<u32>() as u32,
    );

    hr >= 0
}

/// Applies real-time Windows 11 DWM backdrop materials (`LiquidGlass` / `Acrylic` = live Acrylic,
/// `Mica` = live Mica) to the root host window, with Windows 10 SWCA Acrylic fallback.
pub fn apply_window_surface_style<W: HasWindowHandle>(
    parent: &W,
    style: WindowSurfaceStyle,
    dark_mode: bool,
    accent_rgb: [u8; 3],
) {
    #[cfg(target_os = "windows")]
    {
        use raw_window_handle::RawWindowHandle;
        use windows_sys::Win32::Foundation::HWND;

        let Ok(handle) = parent.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return;
        };
        let hwnd = win32.hwnd.get() as HWND;
        if hwnd.is_null() {
            return;
        }

        let dwm_ok = unsafe { apply_surface_backdrop_to_hwnd(hwnd, style, dark_mode, accent_rgb) };
        if !dwm_ok {
            match style {
                WindowSurfaceStyle::LiquidGlass | WindowSurfaceStyle::Transparent => {
                    let tint = if dark_mode { (16, 20, 30, 120) } else { (246, 249, 254, 120) };
                    let _ = window_vibrancy::apply_acrylic(parent, Some(tint));
                }
                WindowSurfaceStyle::Glass => {
                    let _ = window_vibrancy::apply_mica(parent, Some(dark_mode));
                }
                WindowSurfaceStyle::Opaque | WindowSurfaceStyle::MaterialYou => {
                    let _ = window_vibrancy::clear_acrylic(parent);
                    let _ = window_vibrancy::clear_mica(parent);
                }
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (parent, style, dark_mode, accent_rgb);
}

/// Applies real-time Windows 11 DWM backdrop materials to a secondary top-level window
/// owned by the current process (e.g. `Vane Settings`).
pub fn apply_window_surface_style_by_title<W: HasWindowHandle>(
    parent: &W,
    title: &str,
    style: WindowSurfaceStyle,
    dark_mode: bool,
    accent_rgb: [u8; 3],
) {
    #[cfg(target_os = "windows")]
    {
        use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            EnumWindows, GetWindowTextW, GetWindowThreadProcessId,
        };

        let _ = parent;
        #[repr(C)]
        struct EnumCtx<'a> {
            target_pid: u32,
            target_title: &'a [u16],
            found: HWND,
        }
        unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let ctx = &mut *(lparam as *mut EnumCtx<'_>);
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid != ctx.target_pid {
                return 1;
            }
            let mut buf = [0u16; 128];
            let len = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if len > 0 && &buf[..len as usize] == ctx.target_title {
                ctx.found = hwnd;
                return 0;
            }
            1
        }

        let wide: Vec<u16> = title.encode_utf16().collect();
        let mut ctx = EnumCtx {
            target_pid: std::process::id(),
            target_title: &wide,
            found: core::ptr::null_mut(),
        };
        unsafe {
            let _ = EnumWindows(Some(enum_cb), &mut ctx as *mut EnumCtx<'_> as LPARAM);
            if !ctx.found.is_null() {
                let _ = apply_surface_backdrop_to_hwnd(ctx.found, style, dark_mode, accent_rgb);
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    let _ = (parent, title, style, dark_mode, accent_rgb);
}

/// Returns true only when WebView2 extensions may safely be enabled for a tab's `WebContext`.
/// Never enables extensions on private (`Vane Veil`) or internal (`vane://`) WebViews so
/// `profiles/webview2/private` never hits `HRESULT 0x8007139F` environment-option mismatch.
pub(crate) fn should_enable_webview_extensions(
    is_private: bool,
    is_internal: bool,
    enabled_count: usize,
) -> bool {
    !is_private && !is_internal && enabled_count > 0
}

#[cfg(target_os = "windows")]
#[derive(Clone)]
struct SendDownloadOp(
    webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2DownloadOperation,
);

// WebView2 COM download operations are created and invoked strictly on the main UI thread.
#[cfg(target_os = "windows")]
unsafe impl Send for SendDownloadOp {}
#[cfg(target_os = "windows")]
unsafe impl Sync for SendDownloadOp {}

#[cfg(target_os = "windows")]
fn attach_download_operation_observer(
    view: &WebView,
    active_ops: Arc<Mutex<HashMap<u64, SendDownloadOp>>>,
    pending_ids_by_url: Arc<Mutex<HashMap<String, u64>>>,
    next_id: Arc<AtomicU64>,
    tx: Sender<EngineEvent>,
    repaint: Arc<dyn Fn() + Send + Sync>,
) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_4, COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED,
        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED, COREWEBVIEW2_DOWNLOAD_STATE,
        COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED, COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED,
        COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS,
    };
    use webview2_com::{
        take_pwstr, BytesReceivedChangedEventHandler, DownloadStartingEventHandler,
        StateChangedEventHandler,
    };
    use windows_core::{Interface, PWSTR};

    unsafe {
        let core = view.webview();
        let Ok(wv4) = core.cast::<ICoreWebView2_4>() else {
            return;
        };
        let mut token: i64 = 0;
        let handler = DownloadStartingEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else {
                return Ok(());
            };
            let op = args.DownloadOperation()?;
            let mut uri_ptr = PWSTR::null();
            let uri = if op.Uri(&mut uri_ptr).is_ok() {
                take_pwstr(uri_ptr)
            } else {
                String::new()
            };
            let dl_id = pending_ids_by_url
                .lock()
                .ok()
                .and_then(|mut m| m.remove(&uri))
                .unwrap_or_else(|| next_id.load(Ordering::Relaxed).saturating_sub(1).max(1));
            if let Ok(mut ops) = active_ops.lock() {
                ops.insert(dl_id, SendDownloadOp(op.clone()));
            }

            let op_bytes = op.clone();
            let tx_bytes = tx.clone();
            let rp_bytes = repaint.clone();
            let mut tok_b: i64 = 0;
            let _ = op.add_BytesReceivedChanged(
                &BytesReceivedChangedEventHandler::create(Box::new(move |_, _| {
                    let mut rx: i64 = 0;
                    let mut tot: i64 = 0;
                    let _ = op_bytes.BytesReceived(&mut rx);
                    let _ = op_bytes.TotalBytesToReceive(&mut tot);
                    let _ = tx_bytes.send(EngineEvent::DownloadStateChanged {
                        id: dl_id,
                        status: vane_core::DownloadStatus::InProgress,
                        received_bytes: rx.max(0) as u64,
                        total_bytes: tot.max(0) as u64,
                    });
                    rp_bytes();
                    Ok(())
                })),
                &mut tok_b,
            );

            let op_state = op.clone();
            let tx_state = tx.clone();
            let rp_state = repaint.clone();
            let ops_cleanup = active_ops.clone();
            let mut tok_s: i64 = 0;
            let _ = op.add_StateChanged(
                &StateChangedEventHandler::create(Box::new(move |_, _| {
                    let mut st = COREWEBVIEW2_DOWNLOAD_STATE(0);
                    let _ = op_state.State(&mut st);
                    let mut rx: i64 = 0;
                    let mut tot: i64 = 0;
                    let _ = op_state.BytesReceived(&mut rx);
                    let _ = op_state.TotalBytesToReceive(&mut tot);
                    let status = if st == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                        if let Ok(mut ops) = ops_cleanup.lock() {
                            ops.remove(&dl_id);
                        }
                        vane_core::DownloadStatus::Completed
                    } else if st == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED {
                        let mut reason = COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED;
                        let _ = op_state.InterruptReason(&mut reason);
                        if reason == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED {
                            vane_core::DownloadStatus::Paused
                        } else if reason == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_CANCELED {
                            if let Ok(mut ops) = ops_cleanup.lock() {
                                ops.remove(&dl_id);
                            }
                            vane_core::DownloadStatus::Canceled
                        } else {
                            if let Ok(mut ops) = ops_cleanup.lock() {
                                ops.remove(&dl_id);
                            }
                            vane_core::DownloadStatus::Failed
                        }
                    } else if st == COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS {
                        vane_core::DownloadStatus::InProgress
                    } else {
                        vane_core::DownloadStatus::InProgress
                    };
                    let _ = tx_state.send(EngineEvent::DownloadStateChanged {
                        id: dl_id,
                        status,
                        received_bytes: rx.max(0) as u64,
                        total_bytes: tot.max(0) as u64,
                    });
                    rp_state();
                    Ok(())
                })),
                &mut tok_s,
            );
            Ok(())
        }));
        let _ = wv4.add_DownloadStarting(&handler, &mut token);
    }
}

/// Runtime privacy & site policy flags enforced inside WebView2 permissions & init scripts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SitePolicyConfig {
    pub block_notifications: bool,
    pub block_location: bool,
    pub allow_images: bool,
    pub send_dnt: bool,
}

impl Default for SitePolicyConfig {
    fn default() -> Self {
        Self {
            block_notifications: true,
            block_location: true,
            allow_images: true,
            send_dnt: false,
        }
    }
}

struct SpareWebView {
    view: WebView,
    tab_id_slot: Arc<AtomicU64>,
    ctx_kind: u8,
    dark_mode: bool,
    generation: u64,
}

pub struct VaneEngine {
    context_with_ext: WebContext,
    context_plain: WebContext,
    context_private: WebContext,
    staging_dir: PathBuf,
    active_staging_dir: PathBuf,
    enabled_ext_count: usize,
    extensions_synced: bool,
    extensions_loaded_into_profile: bool,
    cdp_port: u16,
    cdp_port_plain: u16,
    devtools_hwnd: Option<isize>,
    devtools_clipper_hwnd: Option<isize>,
    devtools_tab_id: Option<u64>,
    devtools_open_requested_at: Option<std::time::Instant>,
    devtools_known_hwnds: HashSet<isize>,
    devtools_last_rect: Option<ContentRect>,
    devtools_visible: bool,
    download_dir: Arc<Mutex<PathBuf>>,
    ask_download_location: Arc<AtomicBool>,
    next_download_id: Arc<AtomicU64>,
    pending_dl_ids_by_url: Arc<Mutex<HashMap<String, u64>>>,
    #[cfg(target_os = "windows")]
    active_downloads: Arc<Mutex<HashMap<u64, SendDownloadOp>>>,
    chromium_args: String,
    enable_drm: bool,
    security_cfg: SecurityDefenseConfig,
    site_policy: Arc<Mutex<SitePolicyConfig>>,
    views: HashMap<u64, WebView>,
    tab_id_slots: HashMap<u64, Arc<AtomicU64>>,
    spare_web: Option<SpareWebView>,
    spare_internal: Option<SpareWebView>,
    spare_generation: u64,
    last_tab_activity: std::time::Instant,
    last_spare_warm: Option<std::time::Instant>,
    view_context_kind: HashMap<u64, u8>,
    internal_tabs: HashSet<u64>,
    private_tabs: HashSet<u64>,
    last_rects: HashMap<u64, ContentRect>,
    last_visible: HashMap<u64, bool>,
    last_resize_sync: Option<std::time::Instant>,
    pip_grace_until: HashMap<u64, std::time::Instant>,
    pip_active_tabs: Arc<Mutex<HashSet<u64>>>,
    last_sonic_json: Mutex<Option<String>>,
    tx: Sender<EngineEvent>,
    rx: Receiver<EngineEvent>,
    repaint: Arc<dyn Fn() + Send + Sync>,
}

#[cfg(windows)]
fn prompt_save_file_dialog(default_dir: &Path, suggested_filename: &str) -> Option<PathBuf> {
    use core::mem::zeroed;
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetSaveFileNameW, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };

    let mut file_buf = vec![0u16; 1024];
    let suggested_w: Vec<u16> = suggested_filename.encode_utf16().collect();
    let copy_len = suggested_w.len().min(file_buf.len() - 1);
    file_buf[..copy_len].copy_from_slice(&suggested_w[..copy_len]);

    let init_dir_w: Vec<u16> = default_dir
        .to_string_lossy()
        .encode_utf16()
        .chain(core::iter::once(0))
        .collect();
    let title_w: Vec<u16> = "Save Download As\0".encode_utf16().collect();
    let filter_w: Vec<u16> = "All Files (*.*)\0*.*\0\0".encode_utf16().collect();

    unsafe {
        let mut ofn: OPENFILENAMEW = zeroed();
        ofn.lStructSize = core::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.lpstrFilter = filter_w.as_ptr();
        ofn.lpstrFile = file_buf.as_mut_ptr();
        ofn.nMaxFile = file_buf.len() as u32;
        if !default_dir.as_os_str().is_empty() {
            ofn.lpstrInitialDir = init_dir_w.as_ptr();
        }
        ofn.lpstrTitle = title_w.as_ptr();
        ofn.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

        if GetSaveFileNameW(&mut ofn) != 0 {
            let end = file_buf
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(file_buf.len());
            let selected = String::from_utf16_lossy(&file_buf[..end]);
            if !selected.trim().is_empty() {
                return Some(PathBuf::from(selected));
            }
        }
    }
    None
}

#[cfg(not(windows))]
fn prompt_save_file_dialog(_default_dir: &Path, _suggested_filename: &str) -> Option<PathBuf> {
    None
}

/// Opens a native Windows file picker for custom Start Page wallpapers (PNG/JPEG/WebP).
#[cfg(windows)]
pub fn prompt_open_image_file_dialog() -> Option<PathBuf> {
    use core::mem::zeroed;
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };

    let mut file_buf = vec![0u16; 1024];
    let title_w: Vec<u16> = "Choose Start Page Wallpaper\0".encode_utf16().collect();
    let filter_w: Vec<u16> =
        "Image Files (*.png;*.jpg;*.jpeg;*.webp)\0*.png;*.jpg;*.jpeg;*.webp\0All Files (*.*)\0*.*\0\0"
            .encode_utf16()
            .collect();

    unsafe {
        let mut ofn: OPENFILENAMEW = zeroed();
        ofn.lStructSize = core::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.lpstrFilter = filter_w.as_ptr();
        ofn.lpstrFile = file_buf.as_mut_ptr();
        ofn.nMaxFile = file_buf.len() as u32;
        ofn.lpstrTitle = title_w.as_ptr();
        ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

        if GetOpenFileNameW(&mut ofn) != 0 {
            let end = file_buf
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(file_buf.len());
            let selected = String::from_utf16_lossy(&file_buf[..end]);
            if !selected.trim().is_empty() {
                return Some(PathBuf::from(selected));
            }
        }
    }
    None
}

#[cfg(not(windows))]
pub fn prompt_open_image_file_dialog() -> Option<PathBuf> {
    None
}

/// Encodes a local image file (up to 6 MB) as a self-contained CSS `data:image/...;base64,...` URI.
pub fn encode_image_as_data_uri(path: &Path) -> Option<String> {
    const MAX_BYTES: u64 = 6 * 1024 * 1024;
    let meta = fs::metadata(path).ok()?;
    if meta.len() == 0 || meta.len() > MAX_BYTES {
        return None;
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => return None,
    };
    let bytes = fs::read(path).ok()?;
    let b64 = encode_base64(&bytes);
    Some(format!("data:{mime};base64,{b64}"))
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

impl VaneEngine {
    pub fn new(
        workspace_root: &Path,
        dns_provider: DnsProvider,
        block_third_party_cookies: bool,
        enable_drm: bool,
        hardware_acceleration: bool,
        proxy_url: &str,
        repaint: Box<dyn Fn() + Send + Sync>,
    ) -> Self {
        let (tx, rx) = mpsc::channel();
        let data_dir = workspace_root.join("profiles").join("webview2");
        let staging_dir = workspace_root.join("profiles").join("active-extensions");
        let l1 = std::net::TcpListener::bind("127.0.0.1:0").ok();
        let l2 = std::net::TcpListener::bind("127.0.0.1:0").ok();
        let cdp_port = l1
            .as_ref()
            .and_then(|l| l.local_addr().ok())
            .map(|a| a.port())
            .unwrap_or(9229);
        let cdp_port_plain = l2
            .as_ref()
            .and_then(|l| l.local_addr().ok())
            .map(|a| a.port())
            .unwrap_or(9230);
        drop((l1, l2));
        let mut chromium_args = format!(
            "--site-per-process --disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,AudioServiceOutOfProcess,AudioServiceSandbox \
--enable-features=ParallelDownloading,BackForwardCache,SmoothScrolling,DocumentPictureInPictureAPI,AutoPictureInPictureForVideoPlayback,GlobalMediaControls,MediaSessionService,WebAuthentication,ApplicationAudioCaptureWin \
--enable-gpu-rasterization --enable-zero-copy --enable-quic \
--enable-accelerated-video-decode --disable-background-timer-throttling \
--autoplay-policy=no-user-gesture-required"
        );
        if !hardware_acceleration {
            chromium_args.push_str(" --disable-gpu --disable-gpu-compositing");
        }
        if let Some(tpl) = dns_provider.doh_template() {
            chromium_args.push_str(&format!(
                " --dns-over-https-mode=automatic --dns-over-https-templates={tpl}"
            ));
        }
        if block_third_party_cookies {
            chromium_args.push_str(" --block-third-party-cookies");
        }
        let proxy_clean = proxy_url.trim();
        if !proxy_clean.is_empty() {
            chromium_args.push_str(&format!(" --proxy-server={proxy_clean}"));
        }
        Self {
            context_with_ext: WebContext::new(Some(data_dir.join("ext"))),
            context_plain: WebContext::new(Some(data_dir.join("plain"))),
            context_private: WebContext::new(Some(data_dir.join("private"))),
            active_staging_dir: staging_dir.clone(),
            staging_dir,
            enabled_ext_count: 0,
            extensions_synced: false,
            extensions_loaded_into_profile: false,
            cdp_port,
            cdp_port_plain,
            devtools_hwnd: None,
            devtools_clipper_hwnd: None,
            devtools_tab_id: None,
            devtools_open_requested_at: None,
            devtools_known_hwnds: HashSet::new(),
            devtools_last_rect: None,
            devtools_visible: false,
            download_dir: Arc::new(Mutex::new(PathBuf::new())),
            ask_download_location: Arc::new(AtomicBool::new(false)),
            next_download_id: Arc::new(AtomicU64::new(1)),
            pending_dl_ids_by_url: Arc::new(Mutex::new(HashMap::new())),
            #[cfg(target_os = "windows")]
            active_downloads: Arc::new(Mutex::new(HashMap::new())),
            chromium_args,
            enable_drm,
            security_cfg: SecurityDefenseConfig::default(),
            site_policy: Arc::new(Mutex::new(SitePolicyConfig::default())),
            views: HashMap::new(),
            tab_id_slots: HashMap::new(),
            spare_web: None,
            spare_internal: None,
            spare_generation: 0,
            last_tab_activity: std::time::Instant::now(),
            last_spare_warm: None,
            view_context_kind: HashMap::new(),
            internal_tabs: HashSet::new(),
            private_tabs: HashSet::new(),
            last_rects: HashMap::new(),
            last_visible: HashMap::new(),
            last_resize_sync: None,
            pip_grace_until: HashMap::new(),
            pip_active_tabs: Arc::new(Mutex::new(HashSet::new())),
            last_sonic_json: Mutex::new(None),
            tx,
            rx,
            repaint: Arc::from(repaint),
        }
    }

    pub fn set_security_defense(&mut self, cfg: SecurityDefenseConfig) {
        if self.security_cfg != cfg {
            self.security_cfg = cfg;
            self.spare_generation = self.spare_generation.wrapping_add(1);
            self.spare_web = None;
            self.spare_internal = None;
        }
    }

    pub fn set_site_policy(&mut self, cfg: SitePolicyConfig) {
        let changed = self
            .site_policy
            .lock()
            .map(|mut g| {
                if *g != cfg {
                    *g = cfg;
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
        if changed {
            self.spare_generation = self.spare_generation.wrapping_add(1);
            self.spare_web = None;
            self.spare_internal = None;
        }
    }

    pub fn sync_extensions(&mut self, extensions: &[LoadedExtension]) {
        self.spare_generation = self.spare_generation.wrapping_add(1);
        self.spare_web = None;
        self.spare_internal = None;
        self.extensions_loaded_into_profile = false;
        match sync_active_extensions_dir_versioned(&self.staging_dir, extensions) {
            Ok((gen_dir, count)) => {
                self.active_staging_dir = gen_dir;
                self.enabled_ext_count = count;
                self.extensions_synced = true;
            }
            Err(err) => {
                let _ = self.tx.send(EngineEvent::Notice {
                    message: err,
                    is_error: true,
                });
                (self.repaint)();
            }
        }
    }

    pub fn pause_download(&mut self, id: u64) -> bool {
        #[cfg(target_os = "windows")]
        {
            if let Ok(ops) = self.active_downloads.lock() {
                if let Some(op) = ops.get(&id) {
                    unsafe {
                        if op.0.Pause().is_ok() {
                            return true;
                        }
                    }
                }
            }
            false
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = id;
            false
        }
    }

    pub fn resume_download(&mut self, id: u64) -> bool {
        #[cfg(target_os = "windows")]
        {
            if let Ok(ops) = self.active_downloads.lock() {
                if let Some(op) = ops.get(&id) {
                    unsafe {
                        if op.0.Resume().is_ok() {
                            return true;
                        }
                    }
                }
            }
            false
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = id;
            false
        }
    }

    pub fn cancel_download(&mut self, id: u64) -> bool {
        #[cfg(target_os = "windows")]
        {
            let removed = self.active_downloads.lock().ok().and_then(|mut ops| ops.remove(&id));
            if let Some(op) = removed {
                unsafe {
                    if op.0.Cancel().is_ok() {
                        return true;
                    }
                }
            }
            false
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = id;
            false
        }
    }

    pub fn needs_fresh_reload(&self, tab_id: u64) -> bool {
        self.view_context_kind.get(&tab_id).copied() == Some(99)
    }

    /// Marks existing extension-enabled WebViews stale so the next reload recreates them
    /// with the updated `profiles/active-extensions` directory (needed for WebView2).
    pub fn invalidate_extension_contexts(&mut self) {
        let stamp_path = self.staging_dir.with_extension("stamp");
        let _ = fs::remove_file(&stamp_path);
        self.extensions_synced = false;
        self.extensions_loaded_into_profile = false;
        self.spare_generation = self.spare_generation.wrapping_add(1);
        self.spare_web = None;
        self.spare_internal = None;
        for (_, kind) in self.view_context_kind.iter_mut() {
            if *kind != 2 {
                *kind = 99;
            }
        }
    }

    pub fn set_download_dir(&self, dir: PathBuf) {
        if let Ok(mut guard) = self.download_dir.lock() {
            *guard = dir;
        }
    }

    pub fn set_ask_download_location(&self, ask: bool) {
        self.ask_download_location.store(ask, Ordering::Relaxed);
    }

    pub fn active_extensions_dir(&self) -> &PathBuf {
        &self.staging_dir
    }

    pub fn has_tab(&self, tab_id: u64) -> bool {
        self.views.contains_key(&tab_id)
    }

    pub fn is_internal_tab(&self, tab_id: u64) -> bool {
        self.internal_tabs.contains(&tab_id)
    }

    #[allow(clippy::too_many_arguments)]
    fn build_webview_for_slot<W: HasWindowHandle>(
        &mut self,
        initial_tab_id: u64,
        url: &str,
        parent: &W,
        rect: ContentRect,
        is_internal: bool,
        is_private: bool,
        use_ext: bool,
        shield: &ShieldConfig,
        internal_data: &InternalPageData,
        zoom: f64,
        visible: bool,
        initial_html: Option<String>,
    ) -> Result<(WebView, Arc<AtomicU64>), String> {
        let tab_id_slot = Arc::new(AtomicU64::new(initial_tab_id));
        let slot_title = tab_id_slot.clone();
        let slot_load = tab_id_slot.clone();
        let slot_popup = tab_id_slot.clone();
        let slot_ipc = tab_id_slot.clone();

        let tx_title = self.tx.clone();
        let rp_title = self.repaint.clone();
        let tx_load = self.tx.clone();
        let rp_load = self.repaint.clone();
        let tx_ipc = self.tx.clone();
        let rp_ipc = self.repaint.clone();
        let tx_popup = self.tx.clone();
        let rp_popup = self.repaint.clone();
        let tx_dl_start = self.tx.clone();
        let rp_dl_start = self.repaint.clone();
        let dl_dir_ref = self.download_dir.clone();
        let dl_ask_ref = self.ask_download_location.clone();
        let dl_id_ref = self.next_download_id.clone();
        let pending_dl_map = self.pending_dl_ids_by_url.clone();
        let pip_active_ref = self.pip_active_tabs.clone();
        let tx_dl_done = self.tx.clone();
        let rp_dl_done = self.repaint.clone();

        let builder = if is_private {
            WebViewBuilder::new_with_web_context(&mut self.context_private)
        } else if use_ext {
            WebViewBuilder::new_with_web_context(&mut self.context_with_ext)
        } else {
            WebViewBuilder::new_with_web_context(&mut self.context_plain)
        };

        let mut builder = if let Some(html) = initial_html {
            builder.with_html(html)
        } else {
            builder.with_url(url)
        };

        let allow_drm = self.enable_drm;
        let policy_arc = Arc::clone(&self.site_policy);
        builder = builder
            .with_bounds(to_wry_rect(rect))
            .with_visible(visible)
            .with_devtools(true)
            .with_incognito(is_private)
            .with_autoplay(true)
            .with_back_forward_navigation_gestures(true)
            .with_general_autofill_enabled(!is_private)
            .with_permission_handler(move |kind| {
                let pol = policy_arc.lock().map(|g| *g).unwrap_or_default();
                match kind {
                    PermissionKind::Autoplay
                    | PermissionKind::ClipboardRead
                    | PermissionKind::DisplayCapture => PermissionResponse::Allow,
                    PermissionKind::Notifications if pol.block_notifications => {
                        PermissionResponse::Deny
                    }
                    PermissionKind::Geolocation if pol.block_location => PermissionResponse::Deny,
                    PermissionKind::Other if allow_drm => PermissionResponse::Allow,
                    _ => PermissionResponse::Default,
                }
            })
            .with_document_title_changed_handler(move |title| {
                let tab_id = slot_title.load(Ordering::Relaxed);
                if tab_id == 0 {
                    return;
                }
                let _ = tx_title.send(EngineEvent::TitleChanged { tab_id, title });
                rp_title();
            })
            .with_on_page_load_handler(move |event, loaded_url| {
                let tab_id = slot_load.load(Ordering::Relaxed);
                if tab_id == 0 {
                    return;
                }
                match event {
                    PageLoadEvent::Started => {
                        let _ = tx_load.send(EngineEvent::UrlChanged {
                            tab_id,
                            url: loaded_url,
                        });
                        let _ = tx_load.send(EngineEvent::LoadStarted { tab_id });
                    }
                    PageLoadEvent::Finished => {
                        let _ = tx_load.send(EngineEvent::LoadFinished {
                            tab_id,
                            url: loaded_url,
                        });
                    }
                }
                rp_load();
            })
            .with_new_window_req_handler(move |popup_url, _features| {
                let tab_id = slot_popup.load(Ordering::Relaxed);
                if tab_id == 0 {
                    return NewWindowResponse::Deny;
                }
                if !popup_url.is_empty() {
                    let _ = tx_popup.send(EngineEvent::OpenNewTab {
                        url: popup_url,
                        opener_tab_id: tab_id,
                        is_private,
                    });
                    rp_popup();
                }
                NewWindowResponse::Deny
            })
            .with_download_started_handler(move |dl_url, dest_path| {
                let mut filename = dest_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
                    .or_else(|| {
                        dl_url
                            .split('?')
                            .next()
                            .and_then(|s| s.rsplit('/').next())
                            .filter(|s| !s.is_empty())
                            .map(|s| s.to_string())
                    })
                    .unwrap_or_else(|| "download".to_string());

                let configured_dir = dl_dir_ref
                    .lock()
                    .map(|g| g.clone())
                    .unwrap_or_default();
                if dl_ask_ref.load(Ordering::Relaxed) {
                    let Some(chosen) = prompt_save_file_dialog(&configured_dir, &filename) else {
                        return false;
                    };
                    if let Some(name) = chosen.file_name().and_then(|n| n.to_str()) {
                        if !name.is_empty() {
                            filename = name.to_string();
                        }
                    }
                    *dest_path = chosen;
                } else if !configured_dir.as_os_str().is_empty() {
                    let _ = fs::create_dir_all(&configured_dir);
                    *dest_path = configured_dir.join(&filename);
                }
                let id = dl_id_ref.fetch_add(1, Ordering::Relaxed);
                if let Ok(mut map) = pending_dl_map.lock() {
                    map.insert(dl_url.clone(), id);
                }
                let _ = tx_dl_start.send(EngineEvent::DownloadStarted {
                    id,
                    url: dl_url,
                    filename,
                    path: dest_path.to_string_lossy().to_string(),
                });
                rp_dl_start();
                true
            })
            .with_download_completed_handler(move |dl_url, saved_path, success| {
                let _ = tx_dl_done.send(EngineEvent::DownloadCompleted {
                    url: dl_url,
                    path: saved_path.map(|p| p.to_string_lossy().to_string()),
                    success,
                });
                rp_dl_done();
            })
            .with_ipc_handler(move |req| {
                let tab_id = slot_ipc.load(Ordering::Relaxed);
                if tab_id == 0 {
                    return;
                }
                let body = req.body();
                if let Some(rule) = body.strip_prefix("vane_blocked:") {
                    let _ = tx_ipc.send(EngineEvent::TrackerBlocked {
                        tab_id,
                        rule: rule.to_string(),
                    });
                    rp_ipc();
                } else if let Some(rule) = body.strip_prefix("vane_popup_blocked:") {
                    let _ = tx_ipc.send(EngineEvent::PopupBlocked {
                        tab_id,
                        rule: rule.to_string(),
                    });
                    rp_ipc();
                } else if let Some(target) = body.strip_prefix("vane_nav:") {
                    let trimmed = target.trim();
                    if !trimmed.is_empty() {
                        let _ = tx_ipc.send(EngineEvent::NavigateRequested {
                            tab_id,
                            input: trimmed.to_string(),
                        });
                        rp_ipc();
                    }
                } else if let Some(query) = body.strip_prefix("vane_search:") {
                    let trimmed = query.trim();
                    if !trimmed.is_empty() {
                        let _ = tx_ipc.send(EngineEvent::NavigateRequested {
                            tab_id,
                            input: trimmed.to_string(),
                        });
                        rp_ipc();
                    }
                } else if body == "vane_pip_return" {
                    let _ = tx_ipc.send(EngineEvent::PipReturnToTab { tab_id });
                    rp_ipc();
                } else if let Some(json_str) = body.strip_prefix("vane_media:") {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(json_str) {
                        let media = MediaInfo {
                            playing: val
                                .get("playing")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false),
                            muted: val.get("muted").and_then(|v| v.as_bool()).unwrap_or(false),
                            title: val
                                .get("title")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            artist: val
                                .get("artist")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            active: val.get("active").and_then(|v| v.as_bool()).unwrap_or(false),
                            has_video: val
                                .get("hasVideo")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false),
                            in_pip: val.get("inPip").and_then(|v| v.as_bool()).unwrap_or(false),
                            current_time: val
                                .get("currentTime")
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0),
                            duration: val
                                .get("duration")
                                .and_then(|v| v.as_f64())
                                .unwrap_or(0.0),
                        };
                        if let Ok(mut set) = pip_active_ref.lock() {
                            if media.in_pip {
                                set.insert(tab_id);
                            } else {
                                set.remove(&tab_id);
                            }
                        }
                        let _ = tx_ipc.send(EngineEvent::MediaStateChanged { tab_id, media });
                        rp_ipc();
                    }
                } else if let Some(json_str) = body.strip_prefix("vane_ctx:") {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(json_str) {
                        let info = ContextMenuInfo {
                            x: val.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                            y: val.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                            link_url: val
                                .get("linkUrl")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            img_url: val
                                .get("imgUrl")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            selected_text: val
                                .get("selectedText")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            is_editable: val
                                .get("isEditable")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false),
                            can_back: val
                                .get("canBack")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false),
                            can_forward: val
                                .get("canForward")
                                .and_then(|v| v.as_bool())
                                .unwrap_or(false),
                            page_url: val
                                .get("pageUrl")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            media_tag: val
                                .get("mediaTag")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                        };
                        let _ = tx_ipc.send(EngineEvent::ContextMenuRequested { tab_id, info });
                        rp_ipc();
                    }
                } else if let Some(fs_str) = body.strip_prefix("vane_fs:") {
                    let active = fs_str.trim() == "1";
                    let _ = tx_ipc.send(EngineEvent::FullScreenChanged { tab_id, active });
                    rp_ipc();
                } else if let Some(hb_str) = body.strip_prefix("vane_hb:") {
                    let js_heap_mb = hb_str.trim().parse::<f32>().unwrap_or(0.0).max(0.0);
                    let _ = tx_ipc.send(EngineEvent::TabHeartbeat { tab_id, js_heap_mb });
                } else if let Some(lvl_str) = body.strip_prefix("vane_audio_lvl:") {
                    let (rms_part, bands_part) = lvl_str
                        .trim()
                        .split_once('|')
                        .unwrap_or((lvl_str.trim(), ""));
                    if let Ok(level) = rms_part.parse::<f32>() {
                        let mut bands = [0.0_f32; 16];
                        if !bands_part.is_empty() {
                            for (i, s) in bands_part.split(',').take(16).enumerate() {
                                if let Ok(v) = s.parse::<f32>() {
                                    bands[i] = v.clamp(0.0, 1.0);
                                }
                            }
                        } else {
                            for (i, slot) in bands.iter_mut().enumerate() {
                                let factor = 1.0 - (i as f32 - 5.0).abs() * 0.08;
                                *slot = (level * factor).clamp(0.0, 1.0);
                            }
                        }
                        let _ = tx_ipc.send(EngineEvent::AudioLevel {
                            tab_id,
                            level: level.clamp(0.0, 1.0),
                            bands,
                        });
                    }
                } else if let Some(json_str) = body.strip_prefix("vane_dt_log:") {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(json_str) {
                        let _ = tx_ipc.send(EngineEvent::DevToolsLog {
                            tab_id,
                            level: val.get("level").and_then(|v| v.as_str()).unwrap_or("log").to_string(),
                            text: val.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        });
                        rp_ipc();
                    }
                } else if let Some(json_str) = body.strip_prefix("vane_dt_net:") {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(json_str) {
                        let _ = tx_ipc.send(EngineEvent::DevToolsNet {
                            tab_id,
                            method: val.get("method").and_then(|v| v.as_str()).unwrap_or("GET").to_string(),
                            url: val.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            status: val.get("status").and_then(|v| v.as_u64()).unwrap_or(0) as u16,
                            ms: val.get("ms").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                        });
                        rp_ipc();
                    }
                } else if let Some(json_str) = body.strip_prefix("vane_dt_snap:") {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(json_str) {
                        let _ = tx_ipc.send(EngineEvent::DevToolsSnapshot {
                            tab_id,
                            dom_tree: val.get("dom_tree").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            storage: val.get("storage").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                            source: val.get("source").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                        });
                        rp_ipc();
                    }
                } else if let Some(b64) = body.strip_prefix("vane_copy_png:") {
                    let _ = tx_ipc.send(EngineEvent::CopyImagePng {
                        b64: b64.to_string(),
                    });
                    rp_ipc();
                } else if let Some(payload) = body.strip_prefix("vane_save_pdf:") {
                    if let Some((name, b64)) = payload.split_once('|') {
                        let _ = tx_ipc.send(EngineEvent::SavePdfRequested {
                            filename: name.trim().to_string(),
                            b64: b64.to_string(),
                        });
                        rp_ipc();
                    }
                } else if let Some(q) = body.strip_prefix("vane_nt_suggest:") {
                    let _ = tx_ipc.send(EngineEvent::NewtabSuggestRequested {
                        tab_id,
                        query: q.to_string(),
                    });
                    rp_ipc();
                } else if let Some(json_str) = body.strip_prefix("vane_page_ctx:") {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(json_str) {
                        let _ = tx_ipc.send(EngineEvent::PageContextExtracted {
                            tab_id,
                            title: val
                                .get("title")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            url: val
                                .get("url")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            snippet: val
                                .get("snippet")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                        });
                        rp_ipc();
                    }
                } else if let Some(json_str) = body.strip_prefix("vane_notes_save:") {
                    let trimmed = json_str.trim();
                    if !trimmed.is_empty() {
                        let _ = tx_ipc.send(EngineEvent::NotesSaveRequested {
                            json: trimmed.to_string(),
                        });
                        rp_ipc();
                    }
                } else if let Some(cmd) = body.strip_prefix("vane_cmd:") {
                    let trimmed = cmd.trim();
                    if !trimmed.is_empty() {
                        let _ = tx_ipc.send(EngineEvent::Command {
                            tab_id,
                            command: trimmed.to_string(),
                        });
                        rp_ipc();
                    }
                }
            });

        // Batch main-frame initialization scripts into a single COM call for faster tab creation.
        let mut combined_js = String::with_capacity(
            MEDIA_BRIDGE_JS.len()
                + DEVTOOLS_BRIDGE_JS.len()
                + CONTEXT_MENU_JS.len()
                + CWS_BRIDGE_JS.len()
                + 2048,
        );
        if let Ok(guard) = self.last_sonic_json.lock() {
            if let Some(ref json) = *guard {
                combined_js.push_str("window.__vaneInitialSonic = ");
                combined_js.push_str(json);
                combined_js.push_str(";\n;\n");
            }
        }
        combined_js.push_str(MEDIA_BRIDGE_JS);
        combined_js.push_str("\n;\n");
        combined_js.push_str(DEVTOOLS_BRIDGE_JS);
        combined_js.push_str("\n;\n");
        combined_js.push_str(CONTEXT_MENU_JS);
        combined_js.push_str("\n;\n");
        combined_js.push_str(CWS_BRIDGE_JS);

        let shield_js =
            ShieldEngine::build_webview_init_script(shield.enabled, &shield.custom_blocked_hosts);
        if !shield_js.is_empty() {
            combined_js.push_str("\n;\n");
            combined_js.push_str(&shield_js);
        }
        if !is_internal {
            let sec_js = ShieldEngine::build_security_defense_script(&self.security_cfg);
            if !sec_js.is_empty() {
                combined_js.push_str("\n;\n");
                combined_js.push_str(&sec_js);
            }
            let pol = self.site_policy.lock().map(|g| *g).unwrap_or_default();
            let mut pol_js = String::new();
            if pol.block_notifications {
                pol_js.push_str("try{if(window.Notification){Notification.requestPermission=()=>Promise.resolve('denied');Object.defineProperty(Notification,'permission',{get:()=>'denied',configurable:true});}}catch(_){}\n");
            }
            if pol.block_location {
                pol_js.push_str("try{if(navigator.geolocation){const deny=(_,e)=>e&&e({code:1,message:'Blocked by Vane policy'});navigator.geolocation.getCurrentPosition=deny;navigator.geolocation.watchPosition=(_,e)=>{deny(null,e);return 0;};}}catch(_){}\n");
            }
            if pol.send_dnt {
                pol_js.push_str("try{Object.defineProperty(navigator,'doNotTrack',{get:()=>'1',configurable:true});}catch(_){}\n");
            }
            if !pol.allow_images {
                pol_js.push_str("try{const st=document.createElement('style');st.textContent='img,picture{visibility:hidden!important;}';(document.head||document.documentElement).appendChild(st);}catch(_){}\n");
            }
            if !pol_js.is_empty() {
                combined_js.push_str("\n;\n(function(){\n");
                combined_js.push_str(&pol_js);
                combined_js.push_str("})();");
            }
        }

        builder = builder
            .with_user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/134.0.0.0 Safari/537.36")
            .with_initialization_script_for_main_only(combined_js, false);

        if shield.enabled && !is_internal {
            let yt_js = vane_sdk::VaneShieldEngine::youtube_adblock_init_script_for_webview();
            builder = builder.with_initialization_script_for_main_only(yt_js, true);
        }

        let bg_rgba = if internal_data.dark_mode {
            (0x19, 0x19, 0x1B, 0xFF)
        } else {
            (0xFF, 0xFF, 0xFF, 0xFF)
        };
        #[cfg(target_os = "windows")]
        {
            let browser_args = if is_private {
                self.chromium_args.clone()
            } else if use_ext {
                format!(
                    "{} --remote-debugging-port={} --remote-allow-origins=*",
                    self.chromium_args, self.cdp_port
                )
            } else {
                format!(
                    "{} --remote-debugging-port={} --remote-allow-origins=*",
                    self.chromium_args, self.cdp_port_plain
                )
            };
            builder = builder
                .with_additional_browser_args(&browser_args)
                .with_background_color(bg_rgba)
                .with_scroll_bar_style(ScrollBarStyle::FluentOverlay)
                .with_theme(if internal_data.dark_mode {
                    Theme::Dark
                } else {
                    Theme::Light
                });
            if use_ext && self.active_staging_dir.exists() {
                builder = builder.with_browser_extensions_enabled(true);
                if !self.extensions_loaded_into_profile {
                    builder = builder.with_extensions_path(&self.active_staging_dir);
                }
            }
        }

        let webview = builder
            .build_as_child(parent)
            .map_err(|e| format!("vEngine (vRender) failed to start: {e}"))?;

        #[cfg(target_os = "windows")]
        if use_ext && self.active_staging_dir.exists() {
            self.extensions_loaded_into_profile = true;
        }

        #[cfg(target_os = "windows")]
        attach_download_operation_observer(
            &webview,
            self.active_downloads.clone(),
            self.pending_dl_ids_by_url.clone(),
            self.next_download_id.clone(),
            self.tx.clone(),
            self.repaint.clone(),
        );

        if (zoom - 1.0).abs() > 0.01 {
            let _ = webview.zoom(zoom);
        }

        Ok((webview, tab_id_slot))
    }

    pub fn warm_spare_if_idle<W: HasWindowHandle>(
        &mut self,
        parent: &W,
        rect: ContentRect,
        extensions: &[LoadedExtension],
        shield: &ShieldConfig,
        dark_mode: bool,
    ) {
        if self.views.is_empty()
            || self.last_tab_activity.elapsed() < std::time::Duration::from_millis(2400)
            || self
                .last_spare_warm
                .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(1800))
            || (self.spare_web.is_some() && self.spare_internal.is_some())
        {
            return;
        }
        // Build spare WebView2 HWNDs strictly offscreen so creation never flashes a black box over active sites.
        let _ = rect;
        let offscreen_rect = ContentRect {
            x: -32000,
            y: -32000,
            width: 1,
            height: 1,
        };
        if !self.extensions_synced {
            match sync_active_extensions_dir_versioned(&self.staging_dir, extensions) {
                Ok((gen_dir, count)) => {
                    self.active_staging_dir = gen_dir;
                    self.enabled_ext_count = count;
                    self.extensions_synced = true;
                }
                Err(_) => {
                    self.enabled_ext_count = 0;
                    self.extensions_synced = true;
                }
            }
        }
        let data = InternalPageData::minimal(dark_mode);
        let gen = self.spare_generation;
        if self.spare_web.is_none() {
            let use_ext =
                should_enable_webview_extensions(false, false, self.enabled_ext_count);
            let ctx_kind: u8 = if use_ext { 1 } else { 0 };
            if let Ok((view, tab_id_slot)) = self.build_webview_for_slot(
                0,
                "about:blank",
                parent,
                offscreen_rect,
                false,
                false,
                use_ext,
                shield,
                &data,
                1.0,
                false,
                None,
            ) {
                let _ = view.set_visible(false);
                self.spare_web = Some(SpareWebView {
                    view,
                    tab_id_slot,
                    ctx_kind,
                    dark_mode,
                    generation: gen,
                });
            }
            self.last_spare_warm = Some(std::time::Instant::now());
        } else if self.spare_internal.is_none() {
            if let Ok((view, tab_id_slot)) = self.build_webview_for_slot(
                0,
                "about:blank",
                parent,
                offscreen_rect,
                true,
                false,
                false,
                shield,
                &data,
                1.0,
                false,
                Some("<!doctype html><html><head><meta charset='utf-8'></head><body></body></html>".to_string()),
            ) {
                let _ = view.set_visible(false);
                self.spare_internal = Some(SpareWebView {
                    view,
                    tab_id_slot,
                    ctx_kind: 0,
                    dark_mode,
                    generation: gen,
                });
            }
            self.last_spare_warm = Some(std::time::Instant::now());
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn open_tab<W: HasWindowHandle>(
        &mut self,
        tab_id: u64,
        url: &str,
        parent: &W,
        rect: ContentRect,
        extensions: &[LoadedExtension],
        shield: &ShieldConfig,
        internal_data: &InternalPageData,
        zoom: f64,
        is_private: bool,
    ) -> Result<(), String> {
        ensure_parent_clips_children(parent);
        self.last_tab_activity = std::time::Instant::now();

        if !self.extensions_synced {
            match sync_active_extensions_dir_versioned(&self.staging_dir, extensions) {
                Ok((gen_dir, count)) => {
                    self.active_staging_dir = gen_dir;
                    self.enabled_ext_count = count;
                    self.extensions_synced = true;
                }
                Err(_) => {
                    self.enabled_ext_count = 0;
                    self.extensions_synced = true;
                }
            }
        }
        let enabled_count = self.enabled_ext_count;
        let is_internal = is_vane_url(url) || url == "about:blank";
        // Isolate internal vane:// and private Vane Veil tabs from extension WebContext
        // so profiles/webview2/private never hits HRESULT 0x8007139F option mismatch.
        let use_ext = should_enable_webview_extensions(is_private, is_internal, enabled_count);
        let ctx_kind: u8 = if is_private {
            2
        } else if use_ext {
            1
        } else {
            0
        };

        if is_private {
            self.private_tabs.insert(tab_id);
        } else {
            self.private_tabs.remove(&tab_id);
            let maybe_spare = if is_internal {
                self.spare_internal.take()
            } else {
                self.spare_web.take()
            };
            if let Some(sp) = maybe_spare {
                if sp.ctx_kind == ctx_kind
                    && sp.dark_mode == internal_data.dark_mode
                    && sp.generation == self.spare_generation
                {
                    if let Some(old_view) = self.views.remove(&tab_id) {
                        let _ = old_view.set_visible(false);
                        drop(old_view);
                    }
                    if let Some(old_slot) = self.tab_id_slots.remove(&tab_id) {
                        old_slot.store(0, Ordering::Relaxed);
                    }
                    sp.tab_id_slot.store(tab_id, Ordering::Relaxed);
                    wake_and_raise_webview(&sp.view, rect);
                    if (zoom - 1.0).abs() > 0.01 {
                        let _ = sp.view.zoom(zoom);
                    }
                    let load_res = if is_internal {
                        let (title, html) = build_internal_page_html(url, internal_data);
                        self.internal_tabs.insert(tab_id);
                        let _ = self.tx.send(EngineEvent::TitleChanged { tab_id, title });
                        (self.repaint)();
                        sp.view
                            .load_html(&html)
                            .map_err(|e| format!("Failed to render internal page: {e}"))
                    } else {
                        self.internal_tabs.remove(&tab_id);
                        let r = sp
                            .view
                            .load_url(url)
                            .map_err(|e| format!("Navigation failed: {e}"));
                        let _ = sp.view.focus();
                        r
                    };
                    self.views.insert(tab_id, sp.view);
                    self.tab_id_slots.insert(tab_id, sp.tab_id_slot);
                    self.view_context_kind.insert(tab_id, ctx_kind);
                    self.last_rects.insert(tab_id, rect);
                    self.last_visible.insert(tab_id, true);
                    return load_res;
                }
            }
        }

        let initial_html = if is_internal {
            let (title, html) = build_internal_page_html(url, internal_data);
            self.internal_tabs.insert(tab_id);
            let _ = self.tx.send(EngineEvent::TitleChanged { tab_id, title });
            Some(html)
        } else {
            self.internal_tabs.remove(&tab_id);
            None
        };

        let (webview, tab_id_slot) = self.build_webview_for_slot(
            tab_id,
            url,
            parent,
            rect,
            is_internal,
            is_private,
            use_ext,
            shield,
            internal_data,
            zoom,
            true,
            initial_html,
        )?;

        let prev_view = self.views.insert(tab_id, webview);
        if let Some(old_slot) = self.tab_id_slots.insert(tab_id, tab_id_slot) {
            old_slot.store(0, Ordering::Relaxed);
        }
        self.view_context_kind.insert(tab_id, ctx_kind);
        self.last_rects.insert(tab_id, rect);
        self.last_visible.insert(tab_id, true);
        if let Some(old) = prev_view {
            drop(old);
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn navigate<W: HasWindowHandle>(
        &mut self,
        tab_id: u64,
        url: &str,
        parent: &W,
        rect: ContentRect,
        extensions: &[LoadedExtension],
        shield: &ShieldConfig,
        internal_data: &InternalPageData,
        zoom: f64,
        is_private: bool,
    ) -> Result<(), String> {
        self.last_tab_activity = std::time::Instant::now();
        let was_internal = self.internal_tabs.contains(&tab_id);
        let target_internal = is_vane_url(url) || url == "about:blank";
        if was_internal != target_internal {
            // Recreate the WebView instead of calling ICoreWebView2::Navigate on a
            // NavigateToString (data:text/html) WebView, which can stall in WebView2.
            return self.open_tab(
                tab_id,
                url,
                parent,
                rect,
                extensions,
                shield,
                internal_data,
                zoom,
                is_private,
            );
        }
        if let Some(view) = self.views.get(&tab_id) {
            if target_internal {
                let (title, html) = build_internal_page_html(url, internal_data);
                self.internal_tabs.insert(tab_id);
                let _ = self.tx.send(EngineEvent::TitleChanged { tab_id, title });
                (self.repaint)();
                view.load_html(&html)
                    .map_err(|e| format!("Failed to render internal page: {e}"))
            } else {
                self.internal_tabs.remove(&tab_id);
                #[cfg(target_os = "windows")]
                {
                    unsafe {
                        if let Ok(core) = view.controller().CoreWebView2() {
                            let _ = core.Stop();
                        }
                    }
                    let _ = view.set_memory_usage_level(MemoryUsageLevel::Normal);
                }
                if self.last_visible.get(&tab_id).copied() != Some(true) {
                    wake_and_raise_webview(view, rect);
                    self.last_visible.insert(tab_id, true);
                    self.last_rects.insert(tab_id, rect);
                }
                let r = view
                    .load_url(url)
                    .map_err(|e| format!("Navigation failed: {e}"));
                let _ = view.focus();
                r
            }
        } else {
            self.open_tab(
                tab_id,
                url,
                parent,
                rect,
                extensions,
                shield,
                internal_data,
                zoom,
                is_private,
            )
        }
    }

    pub fn refresh_internal_page(
        &mut self,
        tab_id: u64,
        url: &str,
        internal_data: &InternalPageData,
    ) {
        if !is_vane_url(url) && url != "about:blank" {
            return;
        }
        if let Some(view) = self.views.get(&tab_id) {
            let (title, html) = build_internal_page_html(url, internal_data);
            self.internal_tabs.insert(tab_id);
            let _ = view.load_html(&html);
            let _ = self.tx.send(EngineEvent::TitleChanged { tab_id, title });
            (self.repaint)();
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reload_tab_fresh<W: HasWindowHandle>(
        &mut self,
        tab_id: u64,
        url: &str,
        parent: &W,
        rect: ContentRect,
        extensions: &[LoadedExtension],
        shield: &ShieldConfig,
        internal_data: &InternalPageData,
        zoom: f64,
        is_private: bool,
    ) -> Result<(), String> {
        let enabled_count = if self.extensions_synced {
            self.enabled_ext_count
        } else {
            extensions.iter().filter(|e| e.enabled && e.path.exists()).count()
        };
        let target_internal = is_vane_url(url) || url == "about:blank";
        let was_internal = self.internal_tabs.contains(&tab_id);
        let desired_kind: u8 = if is_private {
            2
        } else if should_enable_webview_extensions(is_private, target_internal, enabled_count) {
            1
        } else {
            0
        };
        // Avoid tearing down the WebView HWND unless internal/web or extension WebContext changed
        if was_internal == target_internal
            && self.view_context_kind.get(&tab_id).copied() == Some(desired_kind)
            && self.views.contains_key(&tab_id)
        {
            if let Some(view) = self.views.get(&tab_id) {
                if target_internal {
                    let (title, html) = build_internal_page_html(url, internal_data);
                    self.internal_tabs.insert(tab_id);
                    let _ = view.load_html(&html);
                    let _ = self.tx.send(EngineEvent::TitleChanged { tab_id, title });
                    (self.repaint)();
                } else {
                    self.internal_tabs.remove(&tab_id);
                    let _ = view.reload();
                }
                return Ok(());
            }
        }
        self.open_tab(
            tab_id,
            url,
            parent,
            rect,
            extensions,
            shield,
            internal_data,
            zoom,
            is_private,
        )
    }

    pub fn media_toggle_play(&self, tab_id: u64) {
        if let Some(view) = self.views.get(&tab_id) {
            eval_js_gesture_or_fallback(view, "if(window.__vaneMediaToggle)window.__vaneMediaToggle();");
        }
    }

    pub fn media_next(&self, tab_id: u64) {
        if let Some(view) = self.views.get(&tab_id) {
            eval_js_gesture_or_fallback(view, "if(window.__vaneMediaNext)window.__vaneMediaNext();");
        }
    }

    pub fn media_prev(&self, tab_id: u64) {
        if let Some(view) = self.views.get(&tab_id) {
            eval_js_gesture_or_fallback(view, "if(window.__vaneMediaPrev)window.__vaneMediaPrev();");
        }
    }

    pub fn media_toggle_mute(&self, tab_id: u64) {
        if let Some(view) = self.views.get(&tab_id) {
            eval_js_gesture_or_fallback(view, "if(window.__vaneMediaMute)window.__vaneMediaMute();");
        }
    }

    pub fn media_toggle_pip(&mut self, tab_id: u64) {
        self.pip_grace_until.insert(
            tab_id,
            std::time::Instant::now() + std::time::Duration::from_millis(1200),
        );
        if let Some(view) = self.views.get(&tab_id) {
            eval_js_gesture_or_fallback(
                view,
                "if(window.__vaneMediaTogglePip)window.__vaneMediaTogglePip();",
            );
        }
    }

    pub fn media_enter_pip(&mut self, tab_id: u64) {
        self.pip_grace_until.insert(
            tab_id,
            std::time::Instant::now() + std::time::Duration::from_millis(1200),
        );
        if let Some(view) = self.views.get(&tab_id) {
            eval_js_gesture_or_fallback(
                view,
                "if(window.__vaneMediaEnterPip)window.__vaneMediaEnterPip();",
            );
        }
    }

    pub fn media_exit_pip(&mut self, tab_id: u64) {
        self.pip_grace_until.remove(&tab_id);
        if let Ok(mut set) = self.pip_active_tabs.lock() {
            set.remove(&tab_id);
        }
        if let Some(view) = self.views.get(&tab_id) {
            eval_js_gesture_or_fallback(
                view,
                "if(window.__vaneMediaExitPip)window.__vaneMediaExitPip();",
            );
        }
    }

    pub fn set_audio_enhance(&self, tab_id: u64, boost_pct: u16, mode_id: &str) {
        if let Some(view) = self.views.get(&tab_id) {
            let b = boost_pct.clamp(100, 300);
            let _ = view.evaluate_script(&format!(
                "if(window.__vaneSetAudioEnhance)window.__vaneSetAudioEnhance({b}, '{mode_id}');"
            ));
        }
    }

    pub fn set_audio_enhance_all(&self, boost_pct: u16, mode_id: &str) {
        let b = boost_pct.clamp(100, 400);
        let script = format!(
            "if(window.__vaneSetAudioEnhance)window.__vaneSetAudioEnhance({b}, '{mode_id}');"
        );
        for view in self.views.values() {
            let _ = view.evaluate_script(&script);
        }
    }

    pub fn set_sonic_all(&self, boost_pct: u16, mode_id: &str, eq: &[f32; 10], width: u16, ambience: u16) {
        self.set_sonic_stage(boost_pct, mode_id, eq, width, ambience, 55, 0, 0, 0, 0x3F, true);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_sonic_stage_tab(
        &self,
        tab_id: u64,
        boost_pct: u16,
        mode_id: &str,
        eq: &[f32; 10],
        width: u16,
        ambience: u16,
        stage_depth: u16,
        tweeter_air: i8,
        sub_bass: i8,
        lr_balance: i8,
        surround_mask: u8,
        headphone_mode: bool,
    ) {
        let payload = build_sonic_payload_json(
            boost_pct,
            mode_id,
            eq,
            width,
            ambience,
            stage_depth,
            tweeter_air,
            sub_bass,
            lr_balance,
            surround_mask,
            headphone_mode,
        );
        if let Ok(mut guard) = self.last_sonic_json.lock() {
            *guard = Some(payload.clone());
        }
        let script = format!("if(window.__vaneSetSonic)window.__vaneSetSonic({payload});");
        if let Some(view) = self.views.get(&tab_id) {
            eval_js_gesture_or_fallback(view, &script);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_sonic_stage(
        &self,
        boost_pct: u16,
        mode_id: &str,
        eq: &[f32; 10],
        width: u16,
        ambience: u16,
        stage_depth: u16,
        tweeter_air: i8,
        sub_bass: i8,
        lr_balance: i8,
        surround_mask: u8,
        headphone_mode: bool,
    ) {
        let payload = build_sonic_payload_json(
            boost_pct,
            mode_id,
            eq,
            width,
            ambience,
            stage_depth,
            tweeter_air,
            sub_bass,
            lr_balance,
            surround_mask,
            headphone_mode,
        );
        if let Ok(mut guard) = self.last_sonic_json.lock() {
            *guard = Some(payload.clone());
        }
        let script = format!("if(window.__vaneSetSonic)window.__vaneSetSonic({payload});");
        for view in self.views.values() {
            eval_js_gesture_or_fallback(view, &script);
        }
    }

    pub fn load_html_tab(&mut self, tab_id: u64, html: &str) {
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.load_html(html);
        }
    }

    pub fn request_devtools_snapshot(&self, tab_id: u64) {
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.evaluate_script("if(window.__vaneDtSnapshot)window.__vaneDtSnapshot();");
        }
    }

    /// Captures a WebView2 tab via Chrome DevTools Protocol (`Page.captureScreenshot` for PNG/JPEG,
    /// `Page.printToPDF` for PDF), emitting `EngineEvent::CaptureCompleted` when saved.
    pub fn capture_tab_cdp(
        &self,
        tab_id: u64,
        mode: &str,
        format: &str,
        clip_css: Option<(f64, f64, f64, f64)>,
        out_path: PathBuf,
    ) {
        let tx = self.tx.clone();
        let repaint = self.repaint.clone();
        let mode_s = mode.to_string();
        let fmt_s = format.to_ascii_lowercase();
        let path_s = out_path.to_string_lossy().to_string();

        #[cfg(target_os = "windows")]
        {
            use webview2_com::CallDevToolsProtocolMethodCompletedHandler;
            use windows_core::PCWSTR;

            let Some(view) = self.views.get(&tab_id) else {
                let _ = tx.send(EngineEvent::CaptureCompleted {
                    tab_id,
                    mode: mode_s,
                    format: fmt_s,
                    file_path: path_s,
                    width: 0,
                    height: 0,
                    size_bytes: 0,
                    error: Some("Tab WebView not available.".to_string()),
                });
                repaint();
                return;
            };

            let (method, params) = if fmt_s == "pdf" {
                (
                    "Page.printToPDF",
                    serde_json::json!({
                        "printBackground": true,
                        "preferCSSPageSize": false,
                    })
                    .to_string(),
                )
            } else {
                let mut obj = serde_json::json!({
                    "format": if fmt_s == "jpeg" { "jpeg" } else { "png" },
                    "captureBeyondViewport": mode_s == "full",
                    "fromSurface": true,
                });
                if fmt_s == "jpeg" {
                    obj["quality"] = serde_json::json!(92);
                }
                if let Some((x, y, w, h)) = clip_css {
                    obj["clip"] = serde_json::json!({
                        "x": x,
                        "y": y,
                        "width": w.max(1.0),
                        "height": h.max(1.0),
                        "scale": 1.0,
                    });
                }
                ("Page.captureScreenshot", obj.to_string())
            };

            let method_w: Vec<u16> = format!("{method}\0").encode_utf16().collect();
            let params_w: Vec<u16> = params.encode_utf16().chain(std::iter::once(0)).collect();
            let tx_cb = tx.clone();
            let repaint_cb = repaint.clone();
            let mode_cb = mode_s.clone();
            let fmt_cb = fmt_s.clone();
            let out_cb = out_path.clone();

            let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(
                move |hr: windows_core::Result<()>, json_res: String| -> windows_core::Result<()> {
                    let path_str = out_cb.to_string_lossy().to_string();
                    if let Err(e) = hr {
                        let _ = tx_cb.send(EngineEvent::CaptureCompleted {
                            tab_id,
                            mode: mode_cb,
                            format: fmt_cb,
                            file_path: path_str,
                            width: 0,
                            height: 0,
                            size_bytes: 0,
                            error: Some(format!("Capture failed: {e}")),
                        });
                        repaint_cb();
                        return Ok(());
                    }
                    let parsed = serde_json::from_str::<serde_json::Value>(&json_res).ok();
                    let b64 = parsed
                        .as_ref()
                        .and_then(|v| v.get("data"))
                        .and_then(|v| v.as_str());
                    let Some(b64_str) = b64 else {
                        let _ = tx_cb.send(EngineEvent::CaptureCompleted {
                            tab_id,
                            mode: mode_cb,
                            format: fmt_cb,
                            file_path: path_str,
                            width: 0,
                            height: 0,
                            size_bytes: 0,
                            error: Some("Empty capture payload.".to_string()),
                        });
                        repaint_cb();
                        return Ok(());
                    };
                    let Some(bytes) = crate::pdf::decode_base64(b64_str) else {
                        let _ = tx_cb.send(EngineEvent::CaptureCompleted {
                            tab_id,
                            mode: mode_cb,
                            format: fmt_cb,
                            file_path: path_str,
                            width: 0,
                            height: 0,
                            size_bytes: 0,
                            error: Some("Invalid base64 capture data.".to_string()),
                        });
                        repaint_cb();
                        return Ok(());
                    };
                    if let Some(parent) = out_cb.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(&out_cb, &bytes) {
                        Ok(()) => {
                            let (w, h) = if fmt_cb == "pdf" {
                                (0, 0)
                            } else {
                                read_image_dims_from_bytes(&bytes)
                            };
                            let _ = tx_cb.send(EngineEvent::CaptureCompleted {
                                tab_id,
                                mode: mode_cb,
                                format: fmt_cb,
                                file_path: path_str,
                                width: w,
                                height: h,
                                size_bytes: bytes.len() as u64,
                                error: None,
                            });
                        }
                        Err(e) => {
                            let _ = tx_cb.send(EngineEvent::CaptureCompleted {
                                tab_id,
                                mode: mode_cb,
                                format: fmt_cb,
                                file_path: path_str,
                                width: 0,
                                height: 0,
                                size_bytes: 0,
                                error: Some(format!("Write failed: {e}")),
                            });
                        }
                    }
                    repaint_cb();
                    Ok(())
                },
            ));

            let call_res = unsafe {
                view.controller()
                    .CoreWebView2()
                    .and_then(|core| core.CallDevToolsProtocolMethod(PCWSTR(method_w.as_ptr()), PCWSTR(params_w.as_ptr()), &handler))
            };
            if let Err(e) = call_res {
                let _ = tx.send(EngineEvent::CaptureCompleted {
                    tab_id,
                    mode: mode_s,
                    format: fmt_s,
                    file_path: path_s,
                    width: 0,
                    height: 0,
                    size_bytes: 0,
                    error: Some(format!("CDP invoke failed: {e}")),
                });
                repaint();
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = clip_css;
            let _ = tx.send(EngineEvent::CaptureCompleted {
                tab_id,
                mode: mode_s,
                format: fmt_s,
                file_path: path_s,
                width: 0,
                height: 0,
                size_bytes: 0,
                error: Some("CDP capture is currently Windows-only.".to_string()),
            });
            repaint();
        }
    }

    pub fn eval_devtools(&self, tab_id: u64, code: &str) {
        let js_arg = serde_json::to_string(code).unwrap_or_else(|_| "\"\"".to_string());
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.evaluate_script(&format!(
                "if(window.__vaneDtEval)window.__vaneDtEval({js_arg});"
            ));
        }
    }

    pub fn copy_image_via_page(&self, tab_id: u64, img_url: &str) {
        let js_arg = serde_json::to_string(img_url).unwrap_or_else(|_| "\"\"".to_string());
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.evaluate_script(&format!(
                "if(window.__vaneCopyImageUrl)window.__vaneCopyImageUrl({js_arg});"
            ));
        }
    }

    pub fn inject_gemini_context(&self, tab_id: u64, prompt: &str) {
        let js_arg = serde_json::to_string(prompt).unwrap_or_else(|_| "\"\"".to_string());
        let script = format!(
            "(function(){{ const txt = {js_arg}; const el = document.querySelector('rich-textarea [contenteditable=\"true\"], div[contenteditable=\"true\"], textarea'); if(el){{ el.focus(); if(el.tagName==='TEXTAREA'){{ el.value = txt; el.dispatchEvent(new Event('input', {{bubbles:true}})); }} else {{ el.innerText = txt; el.dispatchEvent(new InputEvent('input', {{bubbles:true}})); }} }} }})();"
        );
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.evaluate_script(&script);
        }
    }

    pub fn media_seek(&self, tab_id: u64, ratio: f64) {
        let clamped = ratio.clamp(0.0, 1.0);
        if let Some(view) = self.views.get(&tab_id) {
            eval_js_gesture_or_fallback(
                view,
                &format!("if(window.__vaneMediaSeek)window.__vaneMediaSeek({clamped:.4});"),
            );
        }
    }

    pub fn clear_browsing_data(&self) -> Result<(), String> {
        if let Some(view) = self.views.values().next() {
            view.clear_all_browsing_data()
                .map_err(|e| format!("Failed to clear Chromium browsing data: {e}"))
        } else {
            Ok(())
        }
    }

    pub fn back(&self, tab_id: u64) {
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.evaluate_script("history.back();");
        }
    }

    pub fn forward(&self, tab_id: u64) {
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.evaluate_script("history.forward();");
        }
    }

    pub fn reload(&self, tab_id: u64, url: &str, internal_data: &InternalPageData) {
        if is_vane_url(url) || url == "about:blank" {
            if let Some(view) = self.views.get(&tab_id) {
                let (title, html) = build_internal_page_html(url, internal_data);
                let _ = view.load_html(&html);
                let _ = self.tx.send(EngineEvent::TitleChanged { tab_id, title });
                (self.repaint)();
            }
            return;
        }
        if let Some(view) = self.views.get(&tab_id) {
            if view.reload().is_err() {
                let _ = view.evaluate_script("location.reload();");
            }
        }
    }

    pub fn open_devtools(&self, tab_id: u64) {
        if let Some(view) = self.views.get(&tab_id) {
            view.open_devtools();
        }
    }

    pub fn hide_docked_devtools(&mut self) {
        #[cfg(target_os = "windows")]
        {
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                DestroyWindow, IsWindow, PostMessageW, WM_CLOSE,
            };
            if let Some(raw) = self.devtools_hwnd.take() {
                unsafe {
                    let h = raw as HWND;
                    if IsWindow(h) != 0 {
                        let _ = PostMessageW(h, WM_CLOSE, 0, 0);
                    }
                }
            }
            if let Some(clip_raw) = self.devtools_clipper_hwnd.take() {
                unsafe {
                    let ch = clip_raw as HWND;
                    if IsWindow(ch) != 0 {
                        let _ = DestroyWindow(ch);
                    }
                }
            }
        }
        self.devtools_tab_id = None;
        self.devtools_open_requested_at = None;
        self.devtools_last_rect = None;
        self.devtools_visible = false;
    }

    /// Undocks the real native Chromium DevTools window back into a standalone floating window.
    pub fn pop_out_devtools(&mut self) {
        #[cfg(target_os = "windows")]
        {
            use core::ffi::c_void;
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                DestroyWindow, GetWindowLongPtrW, IsWindow, SetParent, SetWindowLongPtrW,
                SetWindowPos, GWL_STYLE, SWP_FRAMECHANGED, SWP_NOZORDER, WS_CHILD,
                WS_OVERLAPPEDWINDOW, WS_VISIBLE,
            };
            if let Some(raw) = self.devtools_hwnd.take() {
                unsafe {
                    let h = raw as HWND;
                    if IsWindow(h) != 0 {
                        let ncrp_enabled: i32 = 2; // DWMNCRP_ENABLED
                        let _ = DwmSetWindowAttribute(
                            h,
                            2, // DWMWA_NCRENDERING_POLICY
                            &ncrp_enabled as *const i32 as *const c_void,
                            4,
                        );
                        let style = GetWindowLongPtrW(h, GWL_STYLE);
                        let new_style = (style & !(WS_CHILD as isize))
                            | (WS_OVERLAPPEDWINDOW as isize)
                            | (WS_VISIBLE as isize);
                        let _ = SetParent(h, core::ptr::null_mut());
                        SetWindowLongPtrW(h, GWL_STYLE, new_style);
                        let _ = SetWindowPos(
                            h,
                            core::ptr::null_mut(),
                            120,
                            90,
                            1040,
                            680,
                            SWP_NOZORDER | SWP_FRAMECHANGED,
                        );
                    }
                }
            }
            if let Some(clip_raw) = self.devtools_clipper_hwnd.take() {
                unsafe {
                    let ch = clip_raw as HWND;
                    if IsWindow(ch) != 0 {
                        let _ = DestroyWindow(ch);
                    }
                }
            }
        }
        self.devtools_tab_id = None;
        self.devtools_open_requested_at = None;
        self.devtools_last_rect = None;
        self.devtools_visible = false;
    }

    pub fn discover_ubol_dashboard_url(&self) -> Option<String> {
        let body = query_cdp_json(self.cdp_port)?;
        parse_ubol_extension_dashboard(&body)
    }

    /// Docks the 100% REAL native Chromium DevTools (`ICoreWebView2::OpenDevToolsWindow`)
    /// inside a borderless Win32 clipper child HWND so the redundant Chrome DevTools
    /// titlebar and thick outer frame are cleanly cropped away.
    pub fn sync_docked_devtools<W: HasWindowHandle>(
        &mut self,
        parent: &W,
        tab_id: u64,
        open: bool,
        rect: ContentRect,
        active_page_url: &str,
        _dark_mode: bool,
    ) -> bool {
        if !open
            || active_page_url.is_empty()
            || is_vane_url(active_page_url)
            || active_page_url.starts_with("about:")
        {
            self.hide_docked_devtools();
            return false;
        }

        #[cfg(target_os = "windows")]
        {
            use core::ffi::c_void;
            use raw_window_handle::RawWindowHandle;
            use windows_sys::Win32::Foundation::HWND;
            use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                CreateWindowExW, GetWindowLongPtrW, IsWindow, SetParent, SetWindowLongPtrW,
                SetWindowPos, ShowWindow, GWL_STYLE, SWP_FRAMECHANGED, SWP_NOACTIVATE,
                SWP_NOZORDER, SW_SHOW, WS_BORDER, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN,
                WS_CLIPSIBLINGS, WS_DLGFRAME, WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP,
                WS_SYSMENU, WS_THICKFRAME, WS_VISIBLE,
            };

            let devtools_crops = |dt_hwnd: HWND| -> (i32, i32) {
                let mut dpi = 96u32;
                let dpi_fn: Option<unsafe extern "system" fn(HWND) -> u32> = unsafe {
                    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
                    let u32_mod: Vec<u16> = "user32.dll\0".encode_utf16().collect();
                    let hmod = GetModuleHandleW(u32_mod.as_ptr());
                    if !hmod.is_null() {
                        GetProcAddress(hmod, b"GetDpiForWindow\0".as_ptr())
                            .map(|f| core::mem::transmute(f))
                    } else {
                        None
                    }
                };
                if let Some(f) = dpi_fn {
                    let d = unsafe { f(dt_hwnd) };
                    if d >= 72 {
                        dpi = d;
                    }
                }
                let scale = dpi as f32 / 96.0;
                ((33.0 * scale).round() as i32, (2.0 * scale).round() as i32)
            };

            // Already docked for a different tab -> close old so new tab gets its own real DevTools
            if self.devtools_tab_id.is_some_and(|t| t != tab_id) {
                self.hide_docked_devtools();
            }

            if let Some(raw) = self.devtools_hwnd {
                let h = raw as HWND;
                let alive = unsafe { IsWindow(h) != 0 };
                if !alive {
                    self.hide_docked_devtools();
                } else {
                    unsafe {
                        let clip_h = self.devtools_clipper_hwnd.map(|c| c as HWND).unwrap_or(h);
                        if !self.devtools_visible {
                            ShowWindow(clip_h, SW_SHOW);
                            ShowWindow(h, SW_SHOW);
                            self.devtools_visible = true;
                        }
                        if self.devtools_last_rect != Some(rect) {
                            let w = rect.width.max(120);
                            let hh = rect.height.max(120);
                            if self.devtools_clipper_hwnd.is_some() {
                                let (cap_crop, edge_crop) = devtools_crops(h);
                                let _ = SetWindowPos(
                                    clip_h,
                                    core::ptr::null_mut(),
                                    rect.x,
                                    rect.y,
                                    w,
                                    hh,
                                    SWP_NOZORDER | SWP_NOACTIVATE,
                                );
                                let _ = SetWindowPos(
                                    h,
                                    core::ptr::null_mut(),
                                    -edge_crop,
                                    -cap_crop,
                                    w + edge_crop * 2,
                                    hh + cap_crop + edge_crop,
                                    SWP_NOZORDER | SWP_NOACTIVATE,
                                );
                            } else {
                                let _ = SetWindowPos(
                                    h,
                                    core::ptr::null_mut(),
                                    rect.x,
                                    rect.y,
                                    w,
                                    hh,
                                    SWP_NOZORDER | SWP_NOACTIVATE,
                                );
                            }
                            self.devtools_last_rect = Some(rect);
                        }
                    }
                    return true;
                }
            }

            // Spawn WebView2's REAL DevTools window once per tab
            if self.devtools_open_requested_at.is_none() {
                if let Some(view) = self.views.get(&tab_id) {
                    self.devtools_known_hwnds = find_all_devtools_hwnds();
                    self.devtools_tab_id = Some(tab_id);
                    self.devtools_open_requested_at = Some(std::time::Instant::now());
                    view.open_devtools();
                }
                return true;
            }

            // Poll briefly for the newly opened DevTools HWND and dock it inside our clipper window
            let elapsed = self
                .devtools_open_requested_at
                .map(|t| t.elapsed())
                .unwrap_or_default();
            if elapsed > std::time::Duration::from_secs(6) {
                self.devtools_open_requested_at = None;
                return false;
            }

            let Ok(handle) = parent.window_handle() else {
                return false;
            };
            let RawWindowHandle::Win32(win32) = handle.as_raw() else {
                return false;
            };
            let parent_hwnd = win32.hwnd.get() as HWND;
            let now_hwnds = find_all_devtools_hwnds();
            if let Some(&new_raw) = now_hwnds.difference(&self.devtools_known_hwnds).next() {
                let dt_hwnd = new_raw as HWND;
                let w = rect.width.max(120);
                let hh = rect.height.max(120);
                let class_w: Vec<u16> = "STATIC\0".encode_utf16().collect();
                let empty_w: Vec<u16> = "\0".encode_utf16().collect();
                let clip_hwnd = unsafe {
                    CreateWindowExW(
                        0,
                        class_w.as_ptr(),
                        empty_w.as_ptr(),
                        WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
                        rect.x,
                        rect.y,
                        w,
                        hh,
                        parent_hwnd,
                        core::ptr::null_mut(),
                        core::ptr::null_mut(),
                        core::ptr::null(),
                    )
                };
                let host = if !clip_hwnd.is_null() {
                    self.devtools_clipper_hwnd = Some(clip_hwnd as isize);
                    clip_hwnd
                } else {
                    parent_hwnd
                };
                unsafe {
                    let ncrp_disabled: i32 = 1; // DWMNCRP_DISABLED
                    let _ = DwmSetWindowAttribute(
                        dt_hwnd,
                        2, // DWMWA_NCRENDERING_POLICY
                        &ncrp_disabled as *const i32 as *const c_void,
                        4,
                    );
                    let style = GetWindowLongPtrW(dt_hwnd, GWL_STYLE);
                    let child_style = (style
                        & !((WS_CAPTION
                            | WS_THICKFRAME
                            | WS_POPUP
                            | WS_BORDER
                            | WS_DLGFRAME
                            | WS_SYSMENU
                            | WS_MINIMIZEBOX
                            | WS_MAXIMIZEBOX) as isize))
                        | (WS_CHILD as isize)
                        | (WS_VISIBLE as isize);
                    let _ = SetParent(dt_hwnd, host);
                    SetWindowLongPtrW(dt_hwnd, GWL_STYLE, child_style);
                    if !clip_hwnd.is_null() {
                        let (cap_crop, edge_crop) = devtools_crops(dt_hwnd);
                        let _ = SetWindowPos(
                            clip_hwnd,
                            core::ptr::null_mut(),
                            rect.x,
                            rect.y,
                            w,
                            hh,
                            SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                        );
                        let _ = SetWindowPos(
                            dt_hwnd,
                            core::ptr::null_mut(),
                            -edge_crop,
                            -cap_crop,
                            w + edge_crop * 2,
                            hh + cap_crop + edge_crop,
                            SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                        );
                        ShowWindow(clip_hwnd, SW_SHOW);
                    } else {
                        let _ = SetWindowPos(
                            dt_hwnd,
                            core::ptr::null_mut(),
                            rect.x,
                            rect.y,
                            w,
                            hh,
                            SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                        );
                    }
                    ShowWindow(dt_hwnd, SW_SHOW);
                }
                self.devtools_hwnd = Some(new_raw);
                self.devtools_last_rect = Some(rect);
                self.devtools_visible = true;
                self.devtools_open_requested_at = None;
            }
            true
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (parent, tab_id, rect);
            false
        }
    }

    pub fn set_zoom(&self, tab_id: u64, zoom: f64) {
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.zoom(zoom.clamp(0.5, 2.5));
        }
    }

    pub fn set_split_drag_blur(&self, tab_id: u64, enabled: bool) {
        if let Some(view) = self.views.get(&tab_id) {
            let script = if enabled {
                "document.documentElement.style.transition='filter 180ms cubic-bezier(0.2,0,0,1), transform 180ms cubic-bezier(0.2,0,0,1)';document.documentElement.style.filter='blur(7px)';document.documentElement.style.transform='scale(0.988)';"
            } else {
                "document.documentElement.style.filter='';document.documentElement.style.transform='';"
            };
            let _ = view.evaluate_script(script);
        }
    }

    pub fn set_dark_mode(&self, dark_mode: bool) {
        #[cfg(target_os = "windows")]
        {
            let theme = if dark_mode { Theme::Dark } else { Theme::Light };
            for view in self.views.values() {
                let _ = view.set_theme(theme);
            }
        }
        #[cfg(not(target_os = "windows"))]
        let _ = dark_mode;
    }

    pub fn notify_position_changed(&self) {
        #[cfg(target_os = "windows")]
        for (&id, view) in &self.views {
            if self.last_visible.get(&id).copied() == Some(true) {
                unsafe {
                    let _ = view.controller().NotifyParentWindowPositionChanged();
                }
            }
        }
    }

    pub fn request_page_context(&self, tab_id: u64) {
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.evaluate_script(
                "if(window.__vaneExtractPageContext)window.__vaneExtractPageContext();",
            );
        }
    }

    pub fn set_newtab_news_loading(&self, tab_id: u64, loading: bool) {
        let flag = if loading { "true" } else { "false" };
        self.eval_js(
            tab_id,
            &format!("if(window.__vaneNewsLoading){{window.__vaneNewsLoading({flag});}}"),
        );
    }

    pub fn patch_newtab_news(&self, tab_id: u64, internal_data: &InternalPageData) {
        let html = build_media_insights_html(internal_data);
        let json = serde_json::to_string(&html).unwrap_or_else(|_| "\"\"".to_string());
        self.eval_js(
            tab_id,
            &format!("if(window.__vanePatchNews){{window.__vanePatchNews({json});}}"),
        );
    }

    pub fn eval_js(&self, tab_id: u64, script: &str) {
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.evaluate_script(script);
        }
    }

    /// Launches an interactive in-page element zapper (removes clicked ad/annoyance).
    pub fn cancel_element_picker(&self, tab_id: u64) {
        self.eval_js(
            tab_id,
            "if(window.__vanePickerCancel){window.__vanePickerCancel();}",
        );
    }

    pub fn start_element_zapper(&self, tab_id: u64) {
        let js = r#"(function(){
  if(window.__vanePickerCancel) window.__vanePickerCancel();
  if(window.__vanePickerActive) return;
  window.__vanePickerActive = true;
  const ov = document.createElement('div');
  ov.style.cssText = 'position:fixed;pointer-events:none;z-index:2147483646;border:2px solid #2563EB;background:rgba(37,99,235,0.14);border-radius:4px;transition:all 60ms ease;';
  const tip = document.createElement('div');
  tip.style.cssText = 'position:fixed;top:12px;left:50%;transform:translateX(-50%);z-index:2147483647;background:#0F172A;color:#fff;font:600 12px -apple-system,Segoe UI,sans-serif;padding:6px 8px 6px 14px;border-radius:999px;box-shadow:0 8px 24px rgba(0,0,0,0.3);pointer-events:auto;display:flex;align-items:center;gap:10px;';
  const lbl = document.createElement('span');
  lbl.textContent = 'Click element to remove · Esc or right-click to cancel';
  const cancelBtn = document.createElement('button');
  cancelBtn.type = 'button';
  cancelBtn.textContent = 'Cancel';
  cancelBtn.style.cssText = 'background:rgba(255,255,255,0.16);color:#fff;border:1px solid rgba(255,255,255,0.22);border-radius:999px;padding:3px 10px;font:600 11px -apple-system,Segoe UI,sans-serif;cursor:pointer;';
  tip.appendChild(lbl);
  tip.appendChild(cancelBtn);
  document.documentElement.appendChild(ov);
  document.documentElement.appendChild(tip);
  let last = null;
  function cleanup(){
    window.__vanePickerActive = false;
    delete window.__vanePickerCancel;
    ov.remove(); tip.remove();
    document.removeEventListener('mousemove', onMove, true);
    document.removeEventListener('click', onClick, true);
    window.removeEventListener('keydown', onKey, true);
    window.removeEventListener('contextmenu', onContext, true);
  }
  function onCancel(ev){ ev.preventDefault(); ev.stopPropagation(); cleanup(); }
  function onMove(ev){
    const el = ev.target;
    if(!el || tip.contains(el) || el === document.documentElement || el === document.body) return;
    last = el;
    const r = el.getBoundingClientRect();
    ov.style.left = r.left+'px'; ov.style.top = r.top+'px'; ov.style.width = r.width+'px'; ov.style.height = r.height+'px';
  }
  function onClick(ev){
    if(ev.target && tip.contains(ev.target)) return;
    ev.preventDefault(); ev.stopPropagation();
    if(last && last !== document.body && last !== document.documentElement) last.remove();
    cleanup();
  }
  function onKey(ev){ if(ev.key==='Escape' || ev.keyCode===27){ ev.preventDefault(); ev.stopPropagation(); cleanup(); } }
  function onContext(ev){ ev.preventDefault(); ev.stopPropagation(); cleanup(); }
  window.__vanePickerCancel = cleanup;
  cancelBtn.addEventListener('mousedown', onCancel, true);
  cancelBtn.addEventListener('click', onCancel, true);
  document.addEventListener('mousemove', onMove, true);
  document.addEventListener('click', onClick, true);
  window.addEventListener('keydown', onKey, true);
  window.addEventListener('contextmenu', onContext, true);
})();"#;
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.focus();
        }
        self.eval_js(tab_id, js);
    }

    /// Launches an interactive CSS cosmetic filter picker and persists via `vane_cmd:add_cosmetic:`.
    pub fn start_element_picker(&self, tab_id: u64) {
        let js = r#"(function(){
  if(window.__vanePickerCancel) window.__vanePickerCancel();
  if(window.__vanePickerActive) return;
  window.__vanePickerActive = true;
  const ov = document.createElement('div');
  ov.style.cssText = 'position:fixed;pointer-events:none;z-index:2147483646;border:2px solid #16A34A;background:rgba(22,163,74,0.14);border-radius:4px;transition:all 60ms ease;';
  const tip = document.createElement('div');
  tip.style.cssText = 'position:fixed;top:12px;left:50%;transform:translateX(-50%);z-index:2147483647;background:#0F172A;color:#fff;font:600 12px -apple-system,Segoe UI,sans-serif;padding:6px 8px 6px 14px;border-radius:999px;box-shadow:0 8px 24px rgba(0,0,0,0.3);pointer-events:auto;display:flex;align-items:center;gap:10px;';
  const lbl = document.createElement('span');
  lbl.textContent = 'Click element to block permanently · Esc or right-click to cancel';
  const cancelBtn = document.createElement('button');
  cancelBtn.type = 'button';
  cancelBtn.textContent = 'Cancel';
  cancelBtn.style.cssText = 'background:rgba(255,255,255,0.16);color:#fff;border:1px solid rgba(255,255,255,0.22);border-radius:999px;padding:3px 10px;font:600 11px -apple-system,Segoe UI,sans-serif;cursor:pointer;';
  tip.appendChild(lbl);
  tip.appendChild(cancelBtn);
  document.documentElement.appendChild(ov);
  document.documentElement.appendChild(tip);
  let last = null;
  function buildSel(el){
    if(el.id) return '#' + CSS.escape(el.id);
    if(el.className && typeof el.className === 'string'){
      const cls = el.className.trim().split(/\s+/).filter(Boolean).slice(0,2);
      if(cls.length) return el.tagName.toLowerCase() + '.' + cls.map(c => CSS.escape(c)).join('.');
    }
    return el.tagName.toLowerCase();
  }
  function cleanup(){
    window.__vanePickerActive = false;
    delete window.__vanePickerCancel;
    ov.remove(); tip.remove();
    document.removeEventListener('mousemove', onMove, true);
    document.removeEventListener('click', onClick, true);
    window.removeEventListener('keydown', onKey, true);
    window.removeEventListener('contextmenu', onContext, true);
  }
  function onCancel(ev){ ev.preventDefault(); ev.stopPropagation(); cleanup(); }
  function onMove(ev){
    const el = ev.target;
    if(!el || tip.contains(el) || el === document.documentElement || el === document.body) return;
    last = el;
    const r = el.getBoundingClientRect();
    ov.style.left = r.left+'px'; ov.style.top = r.top+'px'; ov.style.width = r.width+'px'; ov.style.height = r.height+'px';
  }
  function onClick(ev){
    if(ev.target && tip.contains(ev.target)) return;
    ev.preventDefault(); ev.stopPropagation();
    if(last && last !== document.body && last !== document.documentElement){
      const sel = buildSel(last);
      const host = (location.hostname || '').toLowerCase();
      last.style.setProperty('display', 'none', 'important');
      if(window.ipc && window.ipc.postMessage && host && sel){
        window.ipc.postMessage('vane_cmd:add_cosmetic:' + host + '|' + sel);
      }
    }
    cleanup();
  }
  function onKey(ev){ if(ev.key==='Escape' || ev.keyCode===27){ ev.preventDefault(); ev.stopPropagation(); cleanup(); } }
  function onContext(ev){ ev.preventDefault(); ev.stopPropagation(); cleanup(); }
  window.__vanePickerCancel = cleanup;
  cancelBtn.addEventListener('mousedown', onCancel, true);
  cancelBtn.addEventListener('click', onCancel, true);
  document.addEventListener('mousemove', onMove, true);
  document.addEventListener('click', onClick, true);
  window.addEventListener('keydown', onKey, true);
  window.addEventListener('contextmenu', onContext, true);
})();"#;
        if let Some(view) = self.views.get(&tab_id) {
            let _ = view.focus();
        }
        self.eval_js(tab_id, js);
    }

    pub fn inject_cosmetic_rules(&self, tab_id: u64, selectors: &[String]) {
        let json = serde_json::to_string(selectors).unwrap_or_else(|_| "[]".to_string());
        let js = format!(
            "(function(){{const r={json};let s=document.getElementById('vane-cosmetic-rules');if(!s){{s=document.createElement('style');s.id='vane-cosmetic-rules';(document.head||document.documentElement).appendChild(s);}}s.textContent=r.map(x=>x+'{{display:none !important;}}').join('\\n');}})();"
        );
        self.eval_js(tab_id, &js);
    }

    pub fn exit_fullscreen(&self, tab_id: u64) {
        self.eval_js(
            tab_id,
            "try{if(document.fullscreenElement)document.exitFullscreen().catch(()=>{});else if(document.webkitFullscreenElement)document.webkitExitFullscreen();}catch(_){}",
        );
    }

    pub fn sync_panes(&mut self, visible_panes: &[(u64, ContentRect)]) {
        self.sync_panes_with_mode(visible_panes, false);
    }

    pub fn sync_fullscreen_pane<W: HasWindowHandle>(
        &mut self,
        tab_id: u64,
        parent: &W,
        fallback: ContentRect,
    ) {
        let mut rect = fallback;
        #[cfg(windows)]
        if let Ok(wh) = parent.window_handle() {
            if let raw_window_handle::RawWindowHandle::Win32(handle) = wh.as_raw() {
                let hwnd = handle.hwnd.get() as windows_sys::Win32::Foundation::HWND;
                if !hwnd.is_null() {
                    unsafe {
                        use windows_sys::Win32::Foundation::RECT;
                        use windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect;
                        let mut rc: RECT = core::mem::zeroed();
                        if GetClientRect(hwnd, &mut rc) != 0 {
                            let w = (rc.right - rc.left).max(1);
                            let h = (rc.bottom - rc.top).max(1);
                            rect = ContentRect {
                                x: 0,
                                y: 0,
                                width: w,
                                height: h,
                            };
                        }
                    }
                }
            }
        }
        #[cfg(not(windows))]
        let _ = parent;

        self.sync_panes_with_mode(&[(tab_id, rect)], false);
    }

    pub fn sync_panes_with_mode(
        &mut self,
        visible_panes: &[(u64, ContentRect)],
        is_resizing: bool,
    ) {
        let empty = HashSet::new();
        self.sync_panes_smart(visible_panes, is_resizing, &empty, false);
    }

    /// Smart tiered memory governor: keeps visible, playing-media, split, and warm
    /// tabs (<10 min since last use) at `MemoryUsageLevel::Normal` so switching tabs
    /// never discards or reloads pages/videos.
    pub fn sync_panes_smart(
        &mut self,
        visible_panes: &[(u64, ContentRect)],
        _is_resizing: bool,
        warm_tabs: &HashSet<u64>,
        smart_memory: bool,
    ) {
        self.last_resize_sync = None;
        let now = std::time::Instant::now();
        self.pip_grace_until.retain(|_, until| now < *until);
        let pip_active_snapshot: HashSet<u64> = self
            .pip_active_tabs
            .lock()
            .map(|g| g.clone())
            .unwrap_or_default();
        let offscreen = ContentRect {
            x: -32000,
            y: -32000,
            width: 320,
            height: 180,
        };
        // Two-pass zero-flicker pane sync: show & size visible/PiP tabs FIRST,
        // then hide inactive tabs SECOND so switching tabs never flashes blank frame_bg.
        for (&id, view) in &self.views {
            if let Some((_, rect)) = visible_panes.iter().find(|(pid, _)| *pid == id) {
                let became_visible = self.last_visible.get(&id).copied() != Some(true);
                let rect_changed = self.last_rects.get(&id).copied() != Some(*rect);
                if became_visible {
                    let _ = view.set_visible(true);
                    #[cfg(target_os = "windows")]
                    let _ = view.set_memory_usage_level(MemoryUsageLevel::Normal);
                    self.last_visible.insert(id, true);
                }
                if rect_changed || became_visible {
                    #[cfg(target_os = "windows")]
                    {
                        set_bounds_sync(view, *rect);
                    }
                    #[cfg(not(target_os = "windows"))]
                    {
                        let _ = view.set_bounds(to_wry_rect(*rect));
                    }
                    self.last_rects.insert(id, *rect);
                }
            } else if pip_active_snapshot.contains(&id) || self.pip_grace_until.contains_key(&id) {
                // Keep hidden WebView renderer active offscreen while PiP is entering or playing
                // so Chromium never aborts or freezes the floating Picture-in-Picture window.
                if self.last_visible.get(&id).copied() != Some(true) {
                    let _ = view.set_visible(true);
                    #[cfg(target_os = "windows")]
                    let _ = view.set_memory_usage_level(MemoryUsageLevel::Normal);
                    self.last_visible.insert(id, true);
                }
                if self.last_rects.get(&id).copied() != Some(offscreen) {
                    #[cfg(target_os = "windows")]
                    {
                        set_bounds_sync(view, offscreen);
                    }
                    #[cfg(not(target_os = "windows"))]
                    {
                        let _ = view.set_bounds(to_wry_rect(offscreen));
                    }
                    self.last_rects.insert(id, offscreen);
                }
            }
        }
        for (&id, view) in &self.views {
            let is_vis = visible_panes.iter().any(|(pid, _)| *pid == id)
                || pip_active_snapshot.contains(&id)
                || self.pip_grace_until.contains_key(&id);
            if !is_vis && self.last_visible.get(&id).copied() != Some(false) {
                let _ = view.set_visible(false);
                #[cfg(target_os = "windows")]
                {
                    let keep_warm = !smart_memory || warm_tabs.contains(&id);
                    let _ = view.set_memory_usage_level(if keep_warm {
                        MemoryUsageLevel::Normal
                    } else {
                        MemoryUsageLevel::Low
                    });
                }
                self.last_visible.insert(id, false);
            }
        }
    }

    pub fn unload_tab(&mut self, tab_id: u64) {
        if let Some(slot) = self.tab_id_slots.remove(&tab_id) {
            slot.store(0, Ordering::Relaxed);
        }
        if let Some(view) = self.views.remove(&tab_id) {
            if self.private_tabs.remove(&tab_id) && self.private_tabs.is_empty() {
                let _ = view.clear_all_browsing_data();
            }
        }
        self.view_context_kind.remove(&tab_id);
        self.internal_tabs.remove(&tab_id);
        self.last_rects.remove(&tab_id);
        self.last_visible.remove(&tab_id);
        self.pip_grace_until.remove(&tab_id);
        if let Ok(mut set) = self.pip_active_tabs.lock() {
            set.remove(&tab_id);
        }
        let _ = self.tx.send(EngineEvent::FullScreenChanged {
            tab_id,
            active: false,
        });
    }

    pub fn close_tab(&mut self, tab_id: u64) {
        self.unload_tab(tab_id);
    }

    pub fn pump(&mut self) -> Vec<EngineEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            match &ev {
                EngineEvent::LoadStarted { tab_id } => {
                    if self.internal_tabs.contains(tab_id) {
                        continue;
                    }
                }
                EngineEvent::UrlChanged { tab_id, url }
                | EngineEvent::LoadFinished { tab_id, url } => {
                    if self.internal_tabs.contains(tab_id)
                        && (url == "about:blank" || url.starts_with("data:"))
                    {
                        continue;
                    }
                }
                _ => {}
            }
            out.push(ev);
        }
        out
    }

    pub fn shutdown(&mut self) {
        self.hide_docked_devtools();
        for tid in self.private_tabs.drain().collect::<Vec<_>>() {
            if let Some(view) = self.views.remove(&tid) {
                let _ = view.clear_all_browsing_data();
            }
        }
        self.views.clear();
        self.view_context_kind.clear();
        self.internal_tabs.clear();
        self.last_rects.clear();
        self.last_visible.clear();
        self.pip_grace_until.clear();
        if let Ok(mut set) = self.pip_active_tabs.lock() {
            set.clear();
        }
    }
}

#[cfg(windows)]
pub fn is_vane_process_foreground() -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        pid == std::process::id()
    }
}

#[cfg(not(windows))]
pub fn is_vane_process_foreground() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use vane_core::ExtensionManifest;

    #[test]
    fn converts_logical_rect_and_clamps_minimum_size() {
        let r = ContentRect::from_logical(10.0, 20.0, 500.0, 300.0, 1.5);
        assert_eq!(
            r,
            ContentRect {
                x: 15,
                y: 30,
                width: 750,
                height: 450
            }
        );
        let tiny = ContentRect::from_logical(0.0, 0.0, 0.0, -5.0, 1.0);
        assert_eq!(tiny.width, 1);
        assert_eq!(tiny.height, 1);
    }

    #[test]
    fn syncs_only_enabled_extensions_into_staging_dir() {
        let root = std::env::temp_dir().join(format!("vane_stage_v3_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let src_on = root.join("src").join("on");
        let src_off = root.join("src").join("off");
        let staging = root.join("staging");
        fs::create_dir_all(&src_on).unwrap();
        fs::create_dir_all(&src_off).unwrap();
        fs::write(src_on.join("manifest.json"), "{}").unwrap();
        fs::write(src_off.join("manifest.json"), "{}").unwrap();

        let mk = |id: &str, path: PathBuf, enabled: bool| LoadedExtension {
            id: id.to_string(),
            path,
            enabled,
            manifest: ExtensionManifest {
                manifest_version: 3,
                name: id.to_string(),
                version: "1.0".to_string(),
                description: String::new(),
                default_locale: None,
                icons: std::collections::BTreeMap::new(),
                options_page: None,
                options_ui: None,
                permissions: vec![],
                host_permissions: vec![],
                content_scripts: vec![],
                background: None,
                action: None,
            },
        };
        let count =
            sync_active_extensions_dir(&staging, &[mk("on", src_on, true), mk("off", src_off, false)])
                .unwrap();
        assert_eq!(count, 1);
        assert!(staging.join("on").join("manifest.json").exists());
        assert!(!staging.join("off").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn versioned_sync_preserves_active_staging_dir() {
        let root = std::env::temp_dir().join(format!("vane_stage_ver_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let src_on = root.join("src").join("on");
        let staging = root.join("staging");
        fs::create_dir_all(&src_on).unwrap();
        fs::write(src_on.join("manifest.json"), "{}").unwrap();
        let ext = LoadedExtension {
            id: "on".to_string(),
            path: src_on,
            enabled: true,
            manifest: ExtensionManifest {
                manifest_version: 3,
                name: "on".to_string(),
                version: "1.0".to_string(),
                description: String::new(),
                default_locale: None,
                icons: std::collections::BTreeMap::new(),
                options_page: None,
                options_ui: None,
                permissions: vec![],
                host_permissions: vec![],
                content_scripts: vec![],
                background: None,
                action: None,
            },
        };
        let (gen1, c1) = sync_active_extensions_dir_versioned(&staging, &[ext.clone()]).unwrap();
        assert_eq!(c1, 1);
        assert!(gen1.exists());
        assert!(gen1.join("on").join("manifest.json").exists());

        let (gen2, c2) = sync_active_extensions_dir_versioned(&staging, &[ext]).unwrap();
        assert_eq!(c2, 1);
        assert_eq!(gen1, gen2);
        assert!(gen2.join("on").join("manifest.json").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn collects_live_runtime_process_stats() {
        let stats = collect_runtime_process_stats();
        #[cfg(windows)]
        {
            assert!(stats.main_pid > 0);
            assert!(stats.main_ram_mb > 0.0);
        }
        #[cfg(not(windows))]
        let _ = stats;
    }

    #[test]
    fn acoustics_dsp_uses_warm_deharsh_and_itd_crossfeed_not_comb_haas() {
        assert!(MEDIA_BRIDGE_JS.contains("deHarsh"));
        assert!(MEDIA_BRIDGE_JS.contains("0.00038"));
        assert!(MEDIA_BRIDGE_JS.contains("subsonicHp"));
        assert!(MEDIA_BRIDGE_JS.contains("glueComp.knee.value = 24"));
        assert!(MEDIA_BRIDGE_JS.contains("limiter.threshold.value = -1.0"));
        assert!(MEDIA_BRIDGE_JS.contains("warmBody"));
        assert!(!MEDIA_BRIDGE_JS.contains("delayR.delayTime.value = 0.016"));
    }

    #[test]
    fn acoustics_dsp_has_true_ms_stereo_inverter_and_dual_crossfeed() {
        assert!(MEDIA_BRIDGE_JS.contains("sideInv"));
        assert!(MEDIA_BRIDGE_JS.contains("cfLpL"));
        assert!(MEDIA_BRIDGE_JS.contains("cfLpR"));
        assert!(MEDIA_BRIDGE_JS.contains("hasCustomEq"));
        assert!(MEDIA_BRIDGE_JS.contains("canAttachMediaEl"));
        assert!(MEDIA_BRIDGE_JS.contains("__vaneInitialSonic"));
    }

    #[test]
    fn auto_pip_hooks_present_in_media_bridge() {
        assert!(MEDIA_BRIDGE_JS.contains("autoPictureInPicture"));
        assert!(MEDIA_BRIDGE_JS.contains("enterpictureinpicture"));
        assert!(MEDIA_BRIDGE_JS.contains("__vaneMediaEnterPip"));
    }

    #[test]
    fn private_webview_never_enables_extension_env_option() {
        assert!(!should_enable_webview_extensions(true, false, 4));
        assert!(!should_enable_webview_extensions(true, true, 4));
        assert!(!should_enable_webview_extensions(false, true, 4));
        assert!(!should_enable_webview_extensions(false, false, 0));
        assert!(should_enable_webview_extensions(false, false, 1));
    }

    #[test]
    fn benchmark_vane_performance() {
        use std::time::Instant;

        // 1. Win32 process snapshot cost (ToolHelp32 + WorkingSet scan)
        let t_proc = Instant::now();
        let mut last_stats = RuntimeProcessStats::default();
        for _ in 0..5 {
            last_stats = collect_runtime_process_stats();
        }
        let proc_avg_ms = t_proc.elapsed().as_secs_f64() * 1000.0 / 5.0;

        // 2. Internal vane:// HTML generation cost across all 9 pages
        let data = internal_pages::tests_sample_data();
        let pages = [
            "vane://newtab",
            "vane://history",
            "vane://downloads",
            "vane://extensions",
            "vane://settings",
            "vane://inspector",
            "vane://shield",
            "vane://pdf",
            "vane://notes",
        ];
        let mut total_kb = 0.0_f64;
        let t_pages = Instant::now();
        for url in pages {
            let (_, html) = build_internal_page_html(url, &data);
            total_kb += html.len() as f64 / 1024.0;
        }
        let pages_us = t_pages.elapsed().as_secs_f64() * 1_000_000.0;

        // 3. VaneShieldEngine trie/filter throughput (10,000 checks)
        let mut shield = VaneShieldEngine::new();
        shield.rebuild_from_config(
            true,
            2,
            &std::collections::BTreeMap::new(),
            &[],
            &[],
            &std::collections::BTreeMap::new(),
        );
        let urls = [
            "https://doubleclick.net/ad.js",
            "https://www.youtube.com/api/stats/ads?foo=1",
            "https://www.google.com/search?q=rust",
            "https://github.com/rust-lang/rust",
        ];
        let t_shield = Instant::now();
        let mut blocked = 0usize;
        for i in 0..10_000usize {
            let u = urls[i & 3];
            if shield.evaluate_request(u, "https://www.youtube.com/").is_some() {
                blocked += 1;
            }
        }
        let shield_ns = t_shield.elapsed().as_nanos() as f64 / 10_000.0;
        assert!(blocked > 0);

        println!(
            "BENCH process_stats_avg_ms={proc_avg_ms:.2} main_ram_mb={:.1} internal_9pages_us={pages_us:.0} internal_total_kb={total_kb:.1} shield_ns_per_lookup={shield_ns:.1}",
            last_stats.main_ram_mb
        );
    }

    #[test]
    fn parses_cdp_devtools_target_and_skips_devtools_pages() {
        let sample = r#"[
          {"type":"page","url":"http://127.0.0.1:9229/devtools/inspector.html","webSocketDebuggerUrl":"ws://127.0.0.1:9229/devtools/page/SKIP"},
          {"type":"page","url":"https://example.com/app","webSocketDebuggerUrl":"ws://127.0.0.1:9229/devtools/page/ABC"}
        ]"#;
        let out = parse_cdp_target_ws_url(sample, "https://example.com/app").unwrap();
        assert_eq!(out, "ws://127.0.0.1:9229/devtools/page/ABC");
    }

    #[test]
    fn context_menu_js_respects_custom_site_context_menus_in_bubble_phase() {
        assert!(CONTEXT_MENU_JS.contains("ev.defaultPrevented"));
        assert!(CONTEXT_MENU_JS.contains("}, false);"));
        assert!(CONTEXT_MENU_JS.contains("ev.shiftKey || dblOverSite"));
        assert!(CONTEXT_MENU_JS.contains("mediaTag"));
    }

    #[test]
    fn context_menu_js_supports_clipboard_edit_helpers_and_full_selection() {
        assert!(CONTEXT_MENU_JS.contains("__vaneCtxPaste"));
        assert!(CONTEXT_MENU_JS.contains("__vaneCtxCut"));
        assert!(CONTEXT_MENU_JS.contains("__vaneCtxSelectAll"));
        assert!(CONTEXT_MENU_JS.contains("readTargetSelection"));
        assert!(CONTEXT_MENU_JS.contains("sel.slice(0, 100000)"));
        assert!(!CONTEXT_MENU_JS.contains("sel.toString().trim()"));
    }

    #[test]
    fn media_bridge_js_supports_universal_acoustics_and_iframe_sync() {
        assert!(MEDIA_BRIDGE_JS.contains("const WrappedAudio"));
        assert!(MEDIA_BRIDGE_JS.contains("node.shadowRoot"));
        assert!(MEDIA_BRIDGE_JS.contains("probeCorsForOrigin"));
        assert!(MEDIA_BRIDGE_JS.contains("__vaneSonicSync"));
        assert!(MEDIA_BRIDGE_JS.contains("audioCtx.state === 'running'") || MEDIA_BRIDGE_JS.contains("state === 'running'"));
    }

    #[test]
    fn acoustics_dsp_has_no_hrtf_buzz_and_no_hot_dom_wildcard_scan() {
        assert!(!MEDIA_BRIDGE_JS.contains("panningModel = 'HRTF'"));
        assert!(!MEDIA_BRIDGE_JS.contains("createPanner()"));
        assert!(MEDIA_BRIDGE_JS.contains("getFastMediaEls"));
        assert!(MEDIA_BRIDGE_JS.contains("vaneTimeBuf"));
        assert!(MEDIA_BRIDGE_JS.contains("vaneFreqBuf"));
        assert!(MEDIA_BRIDGE_JS.contains("headroomComp"));
        assert!(MEDIA_BRIDGE_JS.contains("msNorm"));
    }

    #[test]
    fn site_policy_config_defaults_and_enforcement_flags() {
        let def = SitePolicyConfig::default();
        assert!(def.block_notifications);
        assert!(def.block_location);
        assert!(def.allow_images);
        assert!(!def.send_dnt);
    }
}
