#![windows_subsystem = "windows"]

use raw_window_handle::{HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle};
use serde::Deserialize;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::num::NonZeroIsize;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Instant;
use vane_core::{
    AppStateSnapshot, Bookmark, ButtonMaterialStyle, SearchEngine, ThemeMode, WindowSurfaceStyle,
};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE};
use windows_sys::Win32::Graphics::Gdi::{GetDC, GetDeviceCaps, ReleaseDC, UpdateWindow, COLOR_WINDOW};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegDeleteTreeW, RegSetValueExW, HKEY, HKEY_CURRENT_USER,
    KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE, REG_SZ,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, GetClientRect, GetMessageW,
    GetSystemMetrics, LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassW,
    SendMessageW, ShowWindow, TranslateMessage, CREATESTRUCTW, GWLP_USERDATA, HTCAPTION, IDC_ARROW,
    MSG, SM_CXSCREEN, SM_CYSCREEN, SW_MINIMIZE, SW_SHOW, WM_APP, WM_CLOSE, WM_DESTROY,
    WM_NCLBUTTONDOWN, WM_SIZE, WNDCLASSW, WS_MINIMIZEBOX, WS_POPUP, WS_VISIBLE,
};
use wry::{Rect, WebView, WebViewBuilder};

const WM_SETUP_EVENT: u32 = WM_APP + 1;
const SETUP_HTML: &str = include_str!("setup_ui.html");
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Deserialize)]
struct SetupOptions {
    theme: String,
    surface: String,
    import_from: String,
    search_engine: String,
    default_browser: bool,
    shortcuts: bool,
    shield: bool,
    acoustics: bool,
    studio: bool,
    smart_memory: bool,
}

impl Default for SetupOptions {
    fn default() -> Self {
        Self {
            theme: "light".to_string(),
            surface: "opaque".to_string(),
            import_from: "Start Fresh".to_string(),
            search_engine: "Google".to_string(),
            default_browser: false,
            shortcuts: true,
            shield: true,
            acoustics: true,
            studio: true,
            smart_memory: true,
        }
    }
}

enum UiEvent {
    Js(String),
    Drag,
    Minimize,
    Close,
    LaunchAndExit,
    StartInstall(SetupOptions),
}

struct AppWindow {
    hwnd: HWND,
    tx: Sender<UiEvent>,
    rx: Receiver<UiEvent>,
    webview: Option<WebView>,
}

struct BorrowedHwnd(HWND);

impl HasWindowHandle for BorrowedHwnd {
    fn window_handle(&self) -> Result<WindowHandle<'_>, raw_window_handle::HandleError> {
        let raw = NonZeroIsize::new(self.0 as isize).expect("valid HWND");
        let handle = Win32WindowHandle::new(raw);
        Ok(unsafe { WindowHandle::borrow_raw(RawWindowHandle::Win32(handle)) })
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("Vane")
}

fn desktop_link_path() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join("Desktop").join("Vane.lnk"))
}

fn start_menu_link_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|p| {
        PathBuf::from(p)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Vane.lnk")
    })
}

fn stop_running_vane() {
    let _ = Command::new("powershell")
        .args([
            "-NoProfile",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "Get-Process -Name 'Vane','vane-app','vEngineWorker' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue",
        ])
        .status();
}

fn create_shortcut(lnk: &Path, target: &Path, work_dir: &Path, icon: &Path) {
    if let Some(parent) = lnk.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let script = format!(
        "$ws=New-Object -ComObject WScript.Shell; $s=$ws.CreateShortcut('{}'); $s.TargetPath='{}'; $s.WorkingDirectory='{}'; $s.IconLocation='{},0'; $s.Description='Vane Browser'; $s.Save()",
        lnk.to_string_lossy().replace('\'', "''"),
        target.to_string_lossy().replace('\'', "''"),
        work_dir.to_string_lossy().replace('\'', "''"),
        icon.to_string_lossy().replace('\'', "''"),
    );
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .status();
}

fn reg_set_sz(hkey: HKEY, name: &str, value: &str) {
    let n = wide(name);
    let v = wide(value);
    unsafe {
        let _ = RegSetValueExW(
            hkey,
            n.as_ptr(),
            0,
            REG_SZ,
            v.as_ptr() as *const u8,
            (v.len() * 2) as u32,
        );
    }
}

fn reg_set_dword(hkey: HKEY, name: &str, value: u32) {
    let n = wide(name);
    unsafe {
        let _ = RegSetValueExW(
            hkey,
            n.as_ptr(),
            0,
            REG_DWORD,
            &value as *const u32 as *const u8,
            4,
        );
    }
}

fn register_uninstaller(dir: &Path, exe: &Path, uninstaller: &Path) {
    let key_path = wide(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\VaneBrowser");
    let mut hkey: HKEY = std::ptr::null_mut();
    let res = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            key_path.as_ptr(),
            0,
            std::ptr::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            std::ptr::null(),
            &mut hkey,
            std::ptr::null_mut(),
        )
    };
    if res == 0 && !hkey.is_null() {
        reg_set_sz(hkey, "DisplayName", "Vane");
        reg_set_sz(hkey, "DisplayVersion", APP_VERSION);
        reg_set_sz(hkey, "Publisher", "KOI");
        reg_set_sz(hkey, "InstallLocation", &dir.to_string_lossy());
        reg_set_sz(hkey, "DisplayIcon", &exe.to_string_lossy());
        reg_set_sz(
            hkey,
            "UninstallString",
            &format!("\"{}\" --uninstall", uninstaller.to_string_lossy()),
        );
        reg_set_sz(
            hkey,
            "URLInfoAbout",
            "https://github.com/koiwaumare/vane",
        );
        reg_set_dword(hkey, "NoModify", 1);
        reg_set_dword(hkey, "NoRepair", 1);
        unsafe { RegCloseKey(hkey) };
    }
}

fn run_uninstall() {
    stop_running_vane();
    if let Some(p) = desktop_link_path() {
        let _ = fs::remove_file(p);
    }
    if let Some(p) = start_menu_link_path() {
        let _ = fs::remove_file(p);
    }
    let key_path = wide(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\VaneBrowser");
    unsafe {
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, key_path.as_ptr());
    }
    let dir = install_dir();
    if dir.exists() {
        let dir_s = dir.to_string_lossy().to_string();
        let _ = Command::new("cmd")
            .args([
                "/C",
                &format!("ping 127.0.0.1 -n 2 > NUL & rmdir /S /Q \"{dir_s}\""),
            ])
            .spawn();
    }
}

fn build_initial_state_from_setup(
    mut state: AppStateSnapshot,
    opts: &SetupOptions,
) -> AppStateSnapshot {
    state.theme = if opts.theme.eq_ignore_ascii_case("dark") {
        ThemeMode::Ink
    } else {
        ThemeMode::Paper
    };
    let (surf, mat) = match opts.surface.to_ascii_lowercase().as_str() {
        "mica" => (WindowSurfaceStyle::Glass, ButtonMaterialStyle::WindowsMica),
        "acrylic" => (
            WindowSurfaceStyle::Transparent,
            ButtonMaterialStyle::WindowsFluent,
        ),
        _ => (WindowSurfaceStyle::Opaque, ButtonMaterialStyle::OpaqueMatte),
    };
    state.window_surface_style = surf;
    state.button_material_style = mat;
    state.custom_button_material = false;
    state.search_engine = match opts.search_engine.to_ascii_lowercase().as_str() {
        "duckduckgo" => SearchEngine::DuckDuckGo,
        "brave" => SearchEngine::Brave,
        "startpage" => SearchEngine::Startpage,
        "bing" => SearchEngine::Bing,
        _ => SearchEngine::Google,
    };
    state.shield.enabled = opts.shield;
    state.enable_vane_acoustics = opts.acoustics;
    state.pdf_studio_enabled = opts.studio;
    state.enable_smart_memory = opts.smart_memory;
    state.onboarding_tour_done = false;
    state
}

fn collect_bookmarks(val: &serde_json::Value, out: &mut Vec<Bookmark>) {
    if out.len() >= 64 {
        return;
    }
    if let Some(obj) = val.as_object() {
        if obj.get("type").and_then(|v| v.as_str()) == Some("url") {
            let name = obj
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let url = obj
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            if !url.is_empty() && (url.starts_with("http://") || url.starts_with("https://")) {
                out.push(Bookmark {
                    title: if name.is_empty() {
                        url.to_string()
                    } else {
                        name.to_string()
                    },
                    url: url.to_string(),
                });
            }
        }
        if let Some(children) = obj.get("children").and_then(|v| v.as_array()) {
            for child in children {
                collect_bookmarks(child, out);
            }
        }
    }
}

fn parse_chromium_bookmarks_json(raw: &str) -> Vec<Bookmark> {
    let Ok(json) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(roots) = json.get("roots").and_then(|v| v.as_object()) {
        for key in ["bookmark_bar", "other", "synced"] {
            if let Some(node) = roots.get(key) {
                collect_bookmarks(node, &mut out);
            }
        }
    }
    out
}

fn import_browser_bookmarks(from: &str) -> Vec<Bookmark> {
    let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
        return Vec::new();
    };
    let path = match from.to_ascii_lowercase().as_str() {
        "chrome" => local
            .join("Google")
            .join("Chrome")
            .join("User Data")
            .join("Default")
            .join("Bookmarks"),
        "edge" => local
            .join("Microsoft")
            .join("Edge")
            .join("User Data")
            .join("Default")
            .join("Bookmarks"),
        _ => return Vec::new(),
    };
    let Ok(raw) = fs::read_to_string(path) else {
        return Vec::new();
    };
    parse_chromium_bookmarks_json(&raw)
}

fn js_escape(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string())
}

fn send_progress(tx: &Sender<UiEvent>, hwnd: isize, pct: u8, ms_idx: u8, detail: &str, speed_mb: u32) {
    let js = format!(
        "window.__vaneSetupProgress({pct}, {ms_idx}, {}, {speed_mb});",
        js_escape(detail)
    );
    let _ = tx.send(UiEvent::Js(js));
    unsafe {
        let _ = PostMessageW(hwnd as HWND, WM_SETUP_EVENT, 0, 0);
    }
}

fn send_error(tx: &Sender<UiEvent>, hwnd: isize, msg: &str) {
    let js = format!("window.__vaneSetupError({});", js_escape(msg));
    let _ = tx.send(UiEvent::Js(js));
    unsafe {
        let _ = PostMessageW(hwnd as HWND, WM_SETUP_EVENT, 0, 0);
    }
}

fn extract_embedded_zip(
    exe_path: &Path,
    dest_dir: &Path,
    tx: &Sender<UiEvent>,
    hwnd: isize,
) -> Result<bool, String> {
    let file = File::open(exe_path).map_err(|e| format!("Failed to open installer: {e}"))?;
    let mut archive = match zip::ZipArchive::new(file) {
        Ok(a) => a,
        Err(_) => return Ok(false),
    };
    let mut total_bytes = 0u64;
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            total_bytes += entry.size();
        }
    }
    let total_bytes = total_bytes.max(1);
    let mut written = 0u64;
    let started = Instant::now();
    let mut buf = vec![0u8; 64 * 1024];

    for i in 0..archive.len() {
        let mut entry = archive
            .by_index(i)
            .map_err(|e| format!("Archive read error: {e}"))?;
        let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out_path = dest_dir.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| format!("mkdir failed: {e}"))?;
            continue;
        }
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
        }
        let mut out = File::create(&out_path).map_err(|e| format!("Write failed: {e}"))?;
        loop {
            let n = entry
                .read(&mut buf)
                .map_err(|e| format!("Decompress failed: {e}"))?;
            if n == 0 {
                break;
            }
            out.write_all(&buf[..n])
                .map_err(|e| format!("Write failed: {e}"))?;
            written += n as u64;
            let pct = 10 + ((written as f64 / total_bytes as f64) * 58.0) as u8;
            let secs = started.elapsed().as_secs_f64().max(0.05);
            let speed = ((written as f64 / (1024.0 * 1024.0)) / secs).round() as u32;
            let detail = format!(
                "{:.1} / {:.1} MB · {} MB/s",
                written as f64 / (1024.0 * 1024.0),
                total_bytes as f64 / (1024.0 * 1024.0),
                speed
            );
            send_progress(tx, hwnd, pct.min(68), 0, &detail, speed);
        }
    }
    Ok(true)
}

fn run_install_worker(opts: SetupOptions, tx: Sender<UiEvent>, hwnd: isize) {
    let dest = install_dir();
    send_progress(&tx, hwnd, 8, 0, "Preparing install folder...", 0);
    stop_running_vane();
    if let Err(e) = fs::create_dir_all(&dest) {
        send_error(&tx, hwnd, &format!("Cannot create {}: {e}", dest.display()));
        return;
    }

    let cur_exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            send_error(&tx, hwnd, &format!("Cannot locate installer: {e}"));
            return;
        }
    };

    match extract_embedded_zip(&cur_exe, &dest, &tx, hwnd) {
        Ok(true) => {}
        Ok(false) => {
            // Dev fallback: copy sibling Vane.exe if run unpackaged
            if let Some(parent) = cur_exe.parent() {
                for name in ["Vane.exe", "vEngineWorker.exe", "vane.ico"] {
                    let src = parent.join(name);
                    if src.exists() {
                        let _ = fs::copy(&src, dest.join(name));
                    }
                }
            }
            if !dest.join("Vane.exe").exists() {
                send_error(
                    &tx,
                    hwnd,
                    "Embedded payload missing. Run scripts/package_release.ps1 to build VaneSetup-1.0.0.exe.",
                );
                return;
            }
        }
        Err(e) => {
            send_error(&tx, hwnd, &e);
            return;
        }
    }

    let uninstaller = dest.join("Uninstall.exe");
    let _ = fs::copy(&cur_exe, &uninstaller);

    send_progress(&tx, hwnd, 74, 1, "Saving your theme & search defaults...", 0);
    let state_path = dest.join("vane_state.json");
    let base_state = fs::read_to_string(&state_path)
        .ok()
        .and_then(|s| serde_json::from_str::<AppStateSnapshot>(&s).ok())
        .unwrap_or_default();
    let mut final_state = build_initial_state_from_setup(base_state, &opts);
    let imported = import_browser_bookmarks(&opts.import_from);
    if !imported.is_empty() {
        for bm in imported {
            if !final_state.bookmarks.iter().any(|b| b.url == bm.url) {
                final_state.bookmarks.push(bm);
            }
        }
    }
    if let Ok(json) = serde_json::to_string_pretty(&final_state) {
        let _ = fs::write(&state_path, json);
    }

    send_progress(&tx, hwnd, 86, 2, "Creating shortcuts & Vane Shield profile...", 0);
    let _ = fs::create_dir_all(dest.join("extensions"));
    let exe = dest.join("Vane.exe");
    let icon = dest.join("vane.ico");
    let icon_path = if icon.exists() { icon.as_path() } else { exe.as_path() };
    if opts.shortcuts {
        if let Some(d) = desktop_link_path() {
            create_shortcut(&d, &exe, &dest, icon_path);
        }
        if let Some(s) = start_menu_link_path() {
            create_shortcut(&s, &exe, &dest, icon_path);
        }
    }

    send_progress(&tx, hwnd, 94, 3, "Registering Windows uninstaller...", 0);
    register_uninstaller(&dest, &exe, &uninstaller);
    if opts.default_browser {
        let _ = Command::new("explorer.exe")
            .arg("ms-settings:defaultapps")
            .spawn();
    }

    send_progress(&tx, hwnd, 100, 4, "Vane 1.0 installed successfully.", 0);
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        windows_sys::Win32::UI::WindowsAndMessaging::WM_NCCREATE => {
            let cs = &*(lparam as *const CREATESTRUCTW);
            windows_sys::Win32::UI::WindowsAndMessaging::SetWindowLongPtrW(
                hwnd,
                GWLP_USERDATA,
                cs.lpCreateParams as isize,
            );
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_SIZE => {
            let ptr = windows_sys::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(
                hwnd,
                GWLP_USERDATA,
            ) as *mut AppWindow;
            if !ptr.is_null() {
                let app = &mut *ptr;
                if let Some(ref wv) = app.webview {
                    let mut cr = RECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    };
                    let _ = GetClientRect(hwnd, &mut cr);
                    let _ = wv.set_bounds(Rect {
                        position: wry::dpi::Position::Physical(wry::dpi::PhysicalPosition::new(0, 0)),
                        size: wry::dpi::Size::Physical(wry::dpi::PhysicalSize::new(
                            (cr.right - cr.left).max(1) as u32,
                            (cr.bottom - cr.top).max(1) as u32,
                        )),
                    });
                }
            }
            0
        }
        WM_SETUP_EVENT => {
            let ptr = windows_sys::Win32::UI::WindowsAndMessaging::GetWindowLongPtrW(
                hwnd,
                GWLP_USERDATA,
            ) as *mut AppWindow;
            if !ptr.is_null() {
                let app = &mut *ptr;
                while let Ok(ev) = app.rx.try_recv() {
                    match ev {
                        UiEvent::Js(script) => {
                            if let Some(ref wv) = app.webview {
                                let _ = wv.evaluate_script(&script);
                            }
                        }
                        UiEvent::Drag => {
                            let _ = ReleaseCapture();
                            let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
                        }
                        UiEvent::Minimize => {
                            let _ = ShowWindow(hwnd, SW_MINIMIZE);
                        }
                        UiEvent::Close => {
                            let _ = PostMessageW(hwnd, WM_CLOSE, 0, 0);
                        }
                        UiEvent::LaunchAndExit => {
                            let exe = install_dir().join("Vane.exe");
                            if exe.exists() {
                                let _ = Command::new(&exe)
                                    .current_dir(install_dir())
                                    .spawn();
                            }
                            let _ = PostMessageW(hwnd, WM_CLOSE, 0, 0);
                        }
                        UiEvent::StartInstall(opts) => {
                            let tx = app.tx.clone();
                            let hwnd_val = app.hwnd as isize;
                            thread::spawn(move || run_install_worker(opts, tx, hwnd_val));
                        }
                    }
                }
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    if std::env::args().any(|a| a.eq_ignore_ascii_case("--uninstall")) {
        run_uninstall();
        return;
    }

    unsafe {
        let hinstance = GetModuleHandleW(std::ptr::null());
        let cls_name = wide("VaneSetupWindowClass");
        let wc = WNDCLASSW {
            style: 0,
            lpfnWndProc: Some(wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: std::ptr::null_mut(),
            hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_WINDOW + 1) as _,
            lpszMenuName: std::ptr::null(),
            lpszClassName: cls_name.as_ptr(),
        };
        let _ = RegisterClassW(&wc);

        let hdc = GetDC(std::ptr::null_mut());
        let dpi = if !hdc.is_null() {
            let d = GetDeviceCaps(hdc, 88); // LOGPIXELSX
            let _ = ReleaseDC(std::ptr::null_mut(), hdc);
            if d > 0 { d } else { 96 }
        } else {
            96
        };
        let scale = (dpi as f32 / 96.0).clamp(1.0, 2.5);
        let sx = GetSystemMetrics(SM_CXSCREEN).max(640);
        let sy = GetSystemMetrics(SM_CYSCREEN).max(480);
        let win_w = ((940.0 * scale).round() as i32).min(sx - 32).max(640);
        let win_h = ((660.0 * scale).round() as i32).min(sy - 64).max(480);
        let px = ((sx - win_w) / 2).max(0);
        let py = ((sy - win_h) / 2).max(0);

        let (tx, rx) = mpsc::channel::<UiEvent>();
        let mut app = Box::new(AppWindow {
            hwnd: std::ptr::null_mut(),
            tx: tx.clone(),
            rx,
            webview: None,
        });

        let title = wide("Vane Setup");
        let hwnd = CreateWindowExW(
            0,
            cls_name.as_ptr(),
            title.as_ptr(),
            WS_POPUP | WS_VISIBLE | WS_MINIMIZEBOX,
            px,
            py,
            win_w,
            win_h,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinstance,
            &mut *app as *mut AppWindow as *mut _,
        );
        if hwnd.is_null() {
            return;
        }
        app.hwnd = hwnd;

        // Round window corners cleanly on Windows 11
        let pref: i32 = 2; // DWMWCP_ROUND
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &pref as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );

        let hwnd_raw = hwnd as isize;
        let tx_ipc = tx.clone();
        let webview = WebViewBuilder::new()
            .with_html(SETUP_HTML)
            .with_ipc_handler(move |req| {
                let body = req.body().trim();
                let ev = if body == "drag" {
                    Some(UiEvent::Drag)
                } else if body == "minimize" {
                    Some(UiEvent::Minimize)
                } else if body == "close" {
                    Some(UiEvent::Close)
                } else if body == "launch" {
                    Some(UiEvent::LaunchAndExit)
                } else if let Some(json) = body.strip_prefix("install:") {
                    let opts = serde_json::from_str::<SetupOptions>(json).unwrap_or_default();
                    Some(UiEvent::StartInstall(opts))
                } else {
                    None
                };
                if let Some(ev) = ev {
                    let _ = tx_ipc.send(ev);
                    let _ = PostMessageW(hwnd_raw as HWND, WM_SETUP_EVENT, 0, 0);
                }
            })
            .build_as_child(&BorrowedHwnd(hwnd));

        if let Ok(wv) = webview {
            let mut cr = RECT {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            let _ = GetClientRect(hwnd, &mut cr);
            let _ = wv.set_bounds(Rect {
                position: wry::dpi::Position::Physical(wry::dpi::PhysicalPosition::new(0, 0)),
                size: wry::dpi::Size::Physical(wry::dpi::PhysicalSize::new(
                    (cr.right - cr.left).max(1) as u32,
                    (cr.bottom - cr.top).max(1) as u32,
                )),
            });
            app.webview = Some(wv);
        }

        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = UpdateWindow(hwnd);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_initial_state_with_opaque_default_and_user_picks() {
        let opts = SetupOptions {
            theme: "dark".to_string(),
            surface: "mica".to_string(),
            search_engine: "DuckDuckGo".to_string(),
            shield: false,
            acoustics: true,
            studio: false,
            smart_memory: true,
            ..Default::default()
        };
        let st = build_initial_state_from_setup(AppStateSnapshot::default(), &opts);
        assert_eq!(st.theme, ThemeMode::Ink);
        assert_eq!(st.window_surface_style, WindowSurfaceStyle::Glass);
        assert_eq!(st.button_material_style, ButtonMaterialStyle::WindowsMica);
        assert_eq!(st.search_engine, SearchEngine::DuckDuckGo);
        assert!(!st.shield.enabled);
        assert!(st.enable_vane_acoustics);
        assert!(!st.pdf_studio_enabled);
        assert!(st.enable_smart_memory);

        let def = build_initial_state_from_setup(AppStateSnapshot::default(), &SetupOptions::default());
        assert_eq!(def.window_surface_style, WindowSurfaceStyle::Opaque);
        assert_eq!(def.button_material_style, ButtonMaterialStyle::OpaqueMatte);
    }

    #[test]
    fn parses_chromium_bookmarks_json_cleanly() {
        let raw = r#"{
            "roots": {
                "bookmark_bar": {
                    "type": "folder",
                    "children": [
                        { "type": "url", "name": "Example", "url": "https://example.com" },
                        { "type": "url", "name": "Bad", "url": "javascript:alert(1)" }
                    ]
                }
            }
        }"#;
        let items = parse_chromium_bookmarks_json(raw);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Example");
        assert_eq!(items[0].url, "https://example.com");
    }

    #[test]
    fn extracts_self_extracting_zip_overlay_cleanly() {
        let dir = std::env::temp_dir().join("vane_setup_sfx_test");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let fake_exe = dir.join("fake_setup.exe");
        let mut buf = b"MZ-FAKE-STUB-HEADER-123456".to_vec();
        let cursor = std::io::Cursor::new(Vec::<u8>::new());
        let mut zw = zip::ZipWriter::new(cursor);
        let opts = zip::write::SimpleFileOptions::default();
        zw.start_file("Vane.exe", opts).unwrap();
        zw.write_all(b"hello-vane").unwrap();
        let zip_bytes = zw.finish().unwrap().into_inner();
        buf.extend_from_slice(&zip_bytes);
        fs::write(&fake_exe, &buf).unwrap();

        let out_dir = dir.join("out");
        fs::create_dir_all(&out_dir).unwrap();
        let (tx, _rx) = mpsc::channel();
        let extracted = extract_embedded_zip(&fake_exe, &out_dir, &tx, 0).unwrap();
        assert!(extracted);
        assert_eq!(fs::read(out_dir.join("Vane.exe")).unwrap(), b"hello-vane");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn extract_embedded_zip_rejects_path_traversal_entries() {
        let dir = std::env::temp_dir().join("vane_setup_zip_slip_test");
        let _ = fs::remove_dir_all(&dir);
        let nested = dir.join("nested");
        fs::create_dir_all(&nested).unwrap();
        let fake_exe = nested.join("fake_setup.exe");
        let mut buf = b"MZ-FAKE-STUB".to_vec();
        let cursor = std::io::Cursor::new(Vec::<u8>::new());
        let mut zw = zip::ZipWriter::new(cursor);
        let opts = zip::write::SimpleFileOptions::default();
        zw.start_file("../evil.dll", opts).unwrap();
        zw.write_all(b"bad").unwrap();
        zw.start_file("Vane.exe", opts).unwrap();
        zw.write_all(b"ok").unwrap();
        let zip_bytes = zw.finish().unwrap().into_inner();
        buf.extend_from_slice(&zip_bytes);
        fs::write(&fake_exe, &buf).unwrap();

        let out_dir = nested.join("out");
        fs::create_dir_all(&out_dir).unwrap();
        let (tx, _rx) = mpsc::channel();
        let extracted = extract_embedded_zip(&fake_exe, &out_dir, &tx, 0).unwrap();
        assert!(extracted);
        assert_eq!(fs::read(out_dir.join("Vane.exe")).unwrap(), b"ok");
        assert!(!nested.join("evil.dll").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
