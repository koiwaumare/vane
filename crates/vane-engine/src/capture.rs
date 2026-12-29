//! Native screen capture, region crop, PNG encoding, and Windows clipboard copy
//! powering Vane's built-in Circle to Search overlay.

use crate::ContentRect;
use raw_window_handle::HasWindowHandle;

#[derive(Debug, Clone)]
pub struct CapturedFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Captures exact physical screen pixels `(x, y, width, height)` via Win32 GDI `BitBlt`
/// for real-time optical refraction/blur backdrops behind floating glass capsules.
pub fn capture_screen_rect_physical(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) -> Result<CapturedFrame, String> {
    #[cfg(windows)]
    {
        use core::mem::{size_of, zeroed};
        use windows_sys::Win32::Graphics::Gdi::{
            BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC,
            GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
            DIB_RGB_COLORS, SRCCOPY,
        };

        let w = width.max(1);
        let h = height.max(1);
        unsafe {
            let screen_dc = GetDC(core::ptr::null_mut());
            if screen_dc.is_null() {
                return Err("GetDC failed".to_string());
            }
            let mem_dc = CreateCompatibleDC(screen_dc);
            if mem_dc.is_null() {
                ReleaseDC(core::ptr::null_mut(), screen_dc);
                return Err("CreateCompatibleDC failed".to_string());
            }
            let bmp = CreateCompatibleBitmap(screen_dc, w, h);
            if bmp.is_null() {
                DeleteDC(mem_dc);
                ReleaseDC(core::ptr::null_mut(), screen_dc);
                return Err("CreateCompatibleBitmap failed".to_string());
            }
            let old = SelectObject(mem_dc, bmp);
            let blt_ok = BitBlt(mem_dc, 0, 0, w, h, screen_dc, x, y, SRCCOPY);

            let mut bi: BITMAPINFO = zeroed();
            bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w;
            bi.bmiHeader.biHeight = -h;
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            bi.bmiHeader.biCompression = BI_RGB;

            let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
            let got = if blt_ok != 0 {
                GetDIBits(
                    mem_dc,
                    bmp,
                    0,
                    h as u32,
                    bgra.as_mut_ptr() as *mut core::ffi::c_void,
                    &mut bi,
                    DIB_RGB_COLORS,
                )
            } else {
                0
            };

            SelectObject(mem_dc, old);
            DeleteObject(bmp);
            DeleteDC(mem_dc);
            ReleaseDC(core::ptr::null_mut(), screen_dc);

            if got == 0 {
                return Err("Screen capture failed".to_string());
            }

            for px in bgra.chunks_exact_mut(4) {
                px.swap(0, 2);
                px[3] = 255;
            }
            Ok(CapturedFrame {
                width: w as u32,
                height: h as u32,
                rgba: bgra,
            })
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (x, y, width, height);
        Err("Screen backdrop capture is supported on Windows".to_string())
    }
}

/// Queries the exact physical screen rectangle `(left, top, width, height)` of a child popup
/// window belonging to `parent`'s PID so backdrop UVs align pixel-perfectly at any DPI.
pub fn query_window_screen_rect<W: HasWindowHandle>(
    parent: &W,
    title: &str,
) -> Option<(i32, i32, i32, i32)> {
    #[cfg(windows)]
    {
        use std::collections::HashMap;
        use std::sync::{Mutex, OnceLock};
        use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT};
        use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            EnumWindows, FindWindowW, GetClientRect, GetWindowTextW, GetWindowThreadProcessId,
            IsWindow,
        };

        unsafe fn client_screen_rect(hwnd: HWND) -> Option<(i32, i32, i32, i32)> {
            let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            if GetClientRect(hwnd, &mut rc) == 0 {
                return None;
            }
            let mut pt = POINT { x: 0, y: 0 };
            if ClientToScreen(hwnd, &mut pt) == 0 {
                return None;
            }
            Some((
                pt.x,
                pt.y,
                (rc.right - rc.left).max(1),
                (rc.bottom - rc.top).max(1),
            ))
        }

        static RECT_HWND_CACHE: OnceLock<Mutex<HashMap<String, isize>>> = OnceLock::new();
        let cache = RECT_HWND_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        if let Ok(mut guard) = cache.lock() {
            if let Some(&hwnd_raw) = guard.get(title) {
                let cand = hwnd_raw as HWND;
                if !cand.is_null() && unsafe { IsWindow(cand) } != 0 {
                    return unsafe { client_screen_rect(cand) };
                }
                guard.remove(title);
            }
        }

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

        let mut target_pid: u32 = 0;
        if let Ok(wh) = parent.window_handle() {
            if let raw_window_handle::RawWindowHandle::Win32(h) = wh.as_raw() {
                let phwnd = h.hwnd.get() as HWND;
                if !phwnd.is_null() {
                    unsafe { GetWindowThreadProcessId(phwnd, &mut target_pid); }
                }
            }
        }
        if target_pid == 0 {
            return None;
        }

        let mut hwnd: HWND = core::ptr::null_mut();
        let title_w_null: Vec<u16> = title.encode_utf16().chain(core::iter::once(0)).collect();
        let fast = unsafe { FindWindowW(core::ptr::null(), title_w_null.as_ptr()) };
        if !fast.is_null() {
            let mut fp: u32 = 0;
            unsafe { GetWindowThreadProcessId(fast, &mut fp); }
            if fp == target_pid {
                hwnd = fast;
            }
        }
        if hwnd.is_null() {
            let title_utf16: Vec<u16> = title.encode_utf16().collect();
            let mut ectx = EnumCtx {
                target_pid,
                target_title: &title_utf16,
                found: core::ptr::null_mut(),
            };
            unsafe { EnumWindows(Some(enum_cb), &mut ectx as *mut EnumCtx<'_> as LPARAM); }
            hwnd = ectx.found;
        }
        if hwnd.is_null() {
            return None;
        }
        if let Ok(mut guard) = cache.lock() {
            guard.insert(title.to_string(), hwnd as isize);
        }
        unsafe { client_screen_rect(hwnd) }
    }
    #[cfg(not(windows))]
    {
        let _ = (parent, title);
        None
    }
}

/// Captures a client-space rectangle of the parent browser window (including child
/// Chromium viewport pixels) via Win32 GDI BitBlt.
pub fn capture_window_rect<W: HasWindowHandle>(
    parent: &W,
    rect: ContentRect,
) -> Result<CapturedFrame, String> {
    #[cfg(windows)]
    {
        use core::mem::{size_of, zeroed};
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::Graphics::Gdi::{
            BitBlt, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC,
            DeleteObject, GetDC, GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER,
            BI_RGB, DIB_RGB_COLORS, SRCCOPY,
        };

        let wh = parent
            .window_handle()
            .map_err(|e| format!("Window handle unavailable: {e}"))?;
        let hwnd = match wh.as_raw() {
            raw_window_handle::RawWindowHandle::Win32(h) => {
                h.hwnd.get() as windows_sys::Win32::Foundation::HWND
            }
            _ => return Err("Unsupported window handle".to_string()),
        };

        let w = rect.width.max(1);
        let h = rect.height.max(1);
        let mut pt = POINT {
            x: rect.x,
            y: rect.y,
        };

        unsafe {
            ClientToScreen(hwnd, &mut pt);
            let screen_dc = GetDC(core::ptr::null_mut());
            if screen_dc.is_null() {
                return Err("GetDC failed".to_string());
            }
            let mem_dc = CreateCompatibleDC(screen_dc);
            if mem_dc.is_null() {
                ReleaseDC(core::ptr::null_mut(), screen_dc);
                return Err("CreateCompatibleDC failed".to_string());
            }
            let bmp = CreateCompatibleBitmap(screen_dc, w, h);
            if bmp.is_null() {
                DeleteDC(mem_dc);
                ReleaseDC(core::ptr::null_mut(), screen_dc);
                return Err("CreateCompatibleBitmap failed".to_string());
            }
            let old = SelectObject(mem_dc, bmp);
            let blt_ok = BitBlt(mem_dc, 0, 0, w, h, screen_dc, pt.x, pt.y, SRCCOPY);

            let mut bi: BITMAPINFO = zeroed();
            bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = w;
            bi.bmiHeader.biHeight = -h; // top-down
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            bi.bmiHeader.biCompression = BI_RGB;

            let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
            let got = if blt_ok != 0 {
                GetDIBits(
                    mem_dc,
                    bmp,
                    0,
                    h as u32,
                    bgra.as_mut_ptr() as *mut core::ffi::c_void,
                    &mut bi,
                    DIB_RGB_COLORS,
                )
            } else {
                0
            };

            SelectObject(mem_dc, old);
            DeleteObject(bmp);
            DeleteDC(mem_dc);
            ReleaseDC(core::ptr::null_mut(), screen_dc);

            if got == 0 {
                return Err("Screen capture failed".to_string());
            }

            // Convert BGRA -> opaque RGBA
            let mut rgba = Vec::with_capacity(bgra.len());
            for chunk in bgra.chunks_exact(4) {
                rgba.push(chunk[2]);
                rgba.push(chunk[1]);
                rgba.push(chunk[0]);
                rgba.push(255);
            }

            Ok(CapturedFrame {
                width: w as u32,
                height: h as u32,
                rgba,
            })
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (parent, rect);
        Err("Circle to Search capture is currently Windows-only.".to_string())
    }
}

/// Crops the captured frame to the inclusive-clamped rectangle and returns PNG bytes.
pub fn crop_captured_to_png_bytes(
    frame: &CapturedFrame,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
) -> Result<(Vec<u8>, Vec<u8>, u32, u32), String> {
    let lx = x0.min(x1).min(frame.width.saturating_sub(1));
    let ty = y0.min(y1).min(frame.height.saturating_sub(1));
    let rx = x0.max(x1).min(frame.width).max(lx + 1);
    let by = y0.max(y1).min(frame.height).max(ty + 1);
    let cw = rx - lx;
    let ch = by - ty;
    let mut crop_rgba = Vec::with_capacity((cw * ch * 4) as usize);
    for y in ty..by {
        let start = ((y * frame.width + lx) * 4) as usize;
        let end = start + (cw * 4) as usize;
        crop_rgba.extend_from_slice(&frame.rgba[start..end]);
    }

    let mut png = Vec::new();
    {
        use image::ImageEncoder;
        let encoder = image::codecs::png::PngEncoder::new(&mut png);
        encoder
            .write_image(&crop_rgba, cw, ch, image::ExtendedColorType::Rgba8)
            .map_err(|e| format!("PNG encode failed: {e}"))?;
    }
    Ok((png, crop_rgba, cw, ch))
}

/// Copies a cropped RGBA image onto the Windows clipboard as CF_DIB (works in
/// Google Lens, Gemini, Paint, browsers, and chat apps).
pub fn copy_rgba_to_windows_clipboard(
    rgba: &[u8],
    width: u32,
    height: u32,
) -> Result<(), String> {
    #[cfg(windows)]
    {
        use core::mem::size_of;
        use windows_sys::Win32::System::DataExchange::{
            CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
        };
        use windows_sys::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};
        use windows_sys::Win32::Graphics::Gdi::{BITMAPINFOHEADER, BI_RGB};
        const CF_DIB: u32 = 8;

        let hdr_len = size_of::<BITMAPINFOHEADER>();
        let px_len = (width as usize) * (height as usize) * 4;
        let total = hdr_len + px_len;

        unsafe {
            if OpenClipboard(core::ptr::null_mut()) == 0 {
                return Err("Could not open Windows clipboard.".to_string());
            }
            let _ = EmptyClipboard();
            let hmem = GlobalAlloc(GMEM_MOVEABLE, total);
            if hmem.is_null() {
                CloseClipboard();
                return Err("Clipboard memory allocation failed.".to_string());
            }
            let dst = GlobalLock(hmem) as *mut u8;
            if dst.is_null() {
                CloseClipboard();
                return Err("Clipboard memory lock failed.".to_string());
            }
            let bih = BITMAPINFOHEADER {
                biSize: hdr_len as u32,
                biWidth: width as i32,
                biHeight: height as i32, // bottom-up DIB for maximum app compatibility
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: px_len as u32,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            };
            core::ptr::copy_nonoverlapping(
                &bih as *const BITMAPINFOHEADER as *const u8,
                dst,
                hdr_len,
            );
            let out_px = dst.add(hdr_len);
            let stride = (width as usize) * 4;
            for y in 0..(height as usize) {
                let src_row = (height as usize - 1 - y) * stride;
                let dst_row = y * stride;
                for x in 0..(width as usize) {
                    let si = src_row + x * 4;
                    let di = dst_row + x * 4;
                    *out_px.add(di) = rgba[si + 2]; // B
                    *out_px.add(di + 1) = rgba[si + 1]; // G
                    *out_px.add(di + 2) = rgba[si]; // R
                    *out_px.add(di + 3) = 255; // A
                }
            }
            let _ = GlobalUnlock(hmem);
            let res = SetClipboardData(CF_DIB, hmem as windows_sys::Win32::Foundation::HANDLE);
            CloseClipboard();
            if res.is_null() {
                return Err("SetClipboardData failed.".to_string());
            }
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = (rgba, width, height);
        Err("Clipboard image copy is currently Windows-only.".to_string())
    }
}

pub fn copy_png_base64_to_clipboard(b64: &str) -> Result<(), String> {
    let bytes = crate::pdf::decode_base64(b64).ok_or_else(|| "Invalid PNG base64.".to_string())?;
    let img = image::load_from_memory(&bytes).map_err(|e| format!("PNG decode failed: {e}"))?;
    let rgba = img.to_rgba8();
    copy_rgba_to_windows_clipboard(rgba.as_raw(), rgba.width(), rgba.height())
}

/// Reads full Unicode text (`CF_UNICODETEXT`) from the Windows clipboard.
pub fn read_windows_clipboard_text() -> Option<String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::DataExchange::{
            CloseClipboard, GetClipboardData, OpenClipboard,
        };
        use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
        const CF_UNICODETEXT: u32 = 13;
        unsafe {
            if OpenClipboard(core::ptr::null_mut()) == 0 {
                return None;
            }
            let h = GetClipboardData(CF_UNICODETEXT);
            if h.is_null() {
                CloseClipboard();
                return None;
            }
            let ptr = GlobalLock(h) as *const u16;
            if ptr.is_null() {
                CloseClipboard();
                return None;
            }
            let mut len = 0usize;
            while *ptr.add(len) != 0 && len < 2_000_000 {
                len += 1;
            }
            let slice = core::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            let _ = GlobalUnlock(h);
            CloseClipboard();
            Some(text)
        }
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Fetches raw bytes over WinHTTP (HTTPS/HTTP) up to `max_bytes` for CORS-proof image copy/save.
pub fn fetch_url_bytes_winhttp(url: &str, max_bytes: usize) -> Result<Vec<u8>, String> {
    #[cfg(windows)]
    {
        use core::ffi::c_void;
        use windows_sys::Win32::Networking::WinHttp::{
            WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
            WinHttpQueryDataAvailable, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_FLAG_SECURE,
        };
        let parsed = url::Url::parse(url).map_err(|e| format!("Invalid URL: {e}"))?;
        let is_https = parsed.scheme().eq_ignore_ascii_case("https");
        if !is_https && !parsed.scheme().eq_ignore_ascii_case("http") {
            return Err("Unsupported URL scheme.".to_string());
        }
        let host = parsed.host_str().ok_or_else(|| "Missing host.".to_string())?;
        let port = parsed.port_or_known_default().unwrap_or(if is_https { 443 } else { 80 });
        let mut path_q = parsed.path().to_string();
        if path_q.is_empty() {
            path_q.push('/');
        }
        if let Some(q) = parsed.query() {
            path_q.push('?');
            path_q.push_str(q);
        }
        let ua: Vec<u16> = "Vane/1.6.54\0".encode_utf16().collect();
        let host_w: Vec<u16> = host.encode_utf16().chain(core::iter::once(0)).collect();
        let verb_w: Vec<u16> = "GET\0".encode_utf16().collect();
        let path_w: Vec<u16> = path_q.encode_utf16().chain(core::iter::once(0)).collect();
        unsafe {
            let session = WinHttpOpen(
                ua.as_ptr(),
                WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
                core::ptr::null(),
                core::ptr::null(),
                0,
            );
            if session.is_null() {
                return Err("WinHttpOpen failed.".to_string());
            }
            let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
            if conn.is_null() {
                WinHttpCloseHandle(session);
                return Err("WinHttpConnect failed.".to_string());
            }
            let flags = if is_https { WINHTTP_FLAG_SECURE } else { 0 };
            let req = WinHttpOpenRequest(
                conn,
                verb_w.as_ptr(),
                path_w.as_ptr(),
                core::ptr::null(),
                core::ptr::null(),
                core::ptr::null(),
                flags,
            );
            if req.is_null() {
                WinHttpCloseHandle(conn);
                WinHttpCloseHandle(session);
                return Err("WinHttpOpenRequest failed.".to_string());
            }
            let ok = WinHttpSendRequest(req, core::ptr::null(), 0, core::ptr::null(), 0, 0, 0) != 0
                && WinHttpReceiveResponse(req, core::ptr::null_mut()) != 0;
            if !ok {
                WinHttpCloseHandle(req);
                WinHttpCloseHandle(conn);
                WinHttpCloseHandle(session);
                return Err("HTTP request failed.".to_string());
            }
            let mut out = Vec::new();
            loop {
                let mut avail: u32 = 0;
                if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                    break;
                }
                let to_read = (avail as usize).min(65_536);
                let mut buf = vec![0u8; to_read];
                let mut read: u32 = 0;
                if WinHttpReadData(req, buf.as_mut_ptr() as *mut c_void, to_read as u32, &mut read) == 0
                    || read == 0
                {
                    break;
                }
                if out.len() + (read as usize) > max_bytes {
                    WinHttpCloseHandle(req);
                    WinHttpCloseHandle(conn);
                    WinHttpCloseHandle(session);
                    return Err("Downloaded payload exceeds size limit.".to_string());
                }
                out.extend_from_slice(&buf[..read as usize]);
            }
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            if out.is_empty() {
                return Err("Empty HTTP response.".to_string());
            }
            Ok(out)
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (url, max_bytes);
        Err("WinHTTP fetch is Windows-only.".to_string())
    }
}

/// Pure-Rust zero-dependency baseline JFIF JPEG encoder (YCbCr 4:4:4, 8×8 FDCT,
/// standard Annex K quantization and Huffman tables).
pub fn save_rgba_as_jpeg(
    rgba: &[u8],
    width: u32,
    height: u32,
    out: &std::path::Path,
    quality: u8,
) -> Result<u64, String> {
    if width == 0 || height == 0 || rgba.len() != (width as usize) * (height as usize) * 4 {
        return Err("Invalid RGBA buffer for JPEG export.".to_string());
    }
    const ZIGZAG: [usize; 64] = [
        0, 1, 8, 16, 9, 2, 3, 10, 17, 24, 32, 25, 18, 11, 4, 5, 12, 19, 26, 33, 40, 48, 41, 34,
        27, 20, 13, 6, 7, 14, 21, 28, 35, 42, 49, 56, 57, 50, 43, 36, 29, 22, 15, 23, 30, 37, 44,
        51, 58, 59, 52, 45, 38, 31, 39, 46, 53, 60, 61, 54, 47, 55, 62, 63,
    ];
    const STD_Y_QT: [u8; 64] = [
        16, 11, 10, 16, 24, 40, 51, 61, 12, 12, 14, 19, 26, 58, 60, 55, 14, 13, 16, 24, 40, 57,
        69, 56, 14, 17, 22, 29, 51, 87, 80, 62, 18, 22, 37, 56, 68, 109, 103, 77, 24, 35, 55, 64,
        81, 104, 113, 92, 49, 64, 78, 87, 103, 121, 120, 101, 72, 92, 95, 98, 112, 100, 103, 99,
    ];
    const STD_C_QT: [u8; 64] = [
        17, 18, 24, 47, 99, 99, 99, 99, 18, 21, 26, 66, 99, 99, 99, 99, 24, 26, 56, 99, 99, 99,
        99, 99, 47, 66, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
        99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99, 99,
    ];
    const Y_DC_BITS: [u8; 16] = [0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0];
    const Y_DC_VALS: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    const C_DC_BITS: [u8; 16] = [0, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0];
    const C_DC_VALS: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    const Y_AC_BITS: [u8; 16] = [0, 2, 1, 3, 3, 2, 4, 3, 5, 5, 4, 4, 0, 0, 1, 0x7d];
    const Y_AC_VALS: [u8; 162] = [
        0x01, 0x02, 0x03, 0x00, 0x04, 0x11, 0x05, 0x12, 0x21, 0x31, 0x41, 0x06, 0x13, 0x51, 0x61,
        0x07, 0x22, 0x71, 0x14, 0x32, 0x81, 0x91, 0xa1, 0x08, 0x23, 0x42, 0xb1, 0xc1, 0x15, 0x52,
        0xd1, 0xf0, 0x24, 0x33, 0x62, 0x72, 0x82, 0x09, 0x0a, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x25,
        0x26, 0x27, 0x28, 0x29, 0x2a, 0x34, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44, 0x45,
        0x46, 0x47, 0x48, 0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63, 0x64,
        0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a, 0x83,
        0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99,
        0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6,
        0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca, 0xd2, 0xd3,
        0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe1, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7, 0xe8,
        0xe9, 0xea, 0xf1, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa,
    ];
    const C_AC_BITS: [u8; 16] = [0, 2, 1, 2, 4, 4, 3, 4, 7, 5, 4, 4, 0, 1, 2, 0x77];
    const C_AC_VALS: [u8; 162] = [
        0x00, 0x01, 0x02, 0x03, 0x11, 0x04, 0x05, 0x21, 0x31, 0x06, 0x12, 0x41, 0x51, 0x07, 0x61,
        0x71, 0x13, 0x22, 0x32, 0x81, 0x08, 0x14, 0x42, 0x91, 0xa1, 0xb1, 0xc1, 0x09, 0x23, 0x33,
        0x52, 0xf0, 0x15, 0x62, 0x72, 0xd1, 0x0a, 0x16, 0x24, 0x34, 0xe1, 0x25, 0xf1, 0x17, 0x18,
        0x19, 0x1a, 0x26, 0x27, 0x28, 0x29, 0x2a, 0x35, 0x36, 0x37, 0x38, 0x39, 0x3a, 0x43, 0x44,
        0x45, 0x46, 0x47, 0x48, 0x49, 0x4a, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5a, 0x63,
        0x64, 0x65, 0x66, 0x67, 0x68, 0x69, 0x6a, 0x73, 0x74, 0x75, 0x76, 0x77, 0x78, 0x79, 0x7a,
        0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97,
        0x98, 0x99, 0x9a, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xb2, 0xb3, 0xb4,
        0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xc2, 0xc3, 0xc4, 0xc5, 0xc6, 0xc7, 0xc8, 0xc9, 0xca,
        0xd2, 0xd3, 0xd4, 0xd5, 0xd6, 0xd7, 0xd8, 0xd9, 0xda, 0xe2, 0xe3, 0xe4, 0xe5, 0xe6, 0xe7,
        0xe8, 0xe9, 0xea, 0xf2, 0xf3, 0xf4, 0xf5, 0xf6, 0xf7, 0xf8, 0xf9, 0xfa,
    ];

    fn scale_qt(base: &[u8; 64], q: u8) -> [u8; 64] {
        let q = q.clamp(1, 100) as i32;
        let s = if q < 50 { 5000 / q } else { 200 - q * 2 };
        let mut out = [0u8; 64];
        for i in 0..64 {
            out[i] = ((base[i] as i32 * s + 50) / 100).clamp(1, 255) as u8;
        }
        out
    }
    fn build_huff(bits: &[u8; 16], vals: &[u8]) -> [(u16, u8); 256] {
        let mut tbl = [(0u16, 0u8); 256];
        let mut code: u16 = 0;
        let mut vi = 0usize;
        for (len_m1, &cnt) in bits.iter().enumerate() {
            let bl = (len_m1 + 1) as u8;
            for _ in 0..cnt {
                tbl[vals[vi] as usize] = (code, bl);
                code += 1;
                vi += 1;
            }
            code <<= 1;
        }
        tbl
    }
    fn fdct8x8(block: &mut [f32; 64]) {
        const C: [f32; 8] = [0.707_106_77, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
        let mut tmp = [0.0_f32; 64];
        for y in 0..8 {
            for u in 0..8 {
                let mut sum = 0.0_f32;
                for x in 0..8 {
                    let ang = ((2 * x + 1) * u) as f32 * std::f32::consts::PI / 16.0;
                    sum += block[y * 8 + x] * ang.cos();
                }
                tmp[y * 8 + u] = 0.5 * C[u] * sum;
            }
        }
        for x in 0..8 {
            for v in 0..8 {
                let mut sum = 0.0_f32;
                for y in 0..8 {
                    let ang = ((2 * y + 1) * v) as f32 * std::f32::consts::PI / 16.0;
                    sum += tmp[y * 8 + x] * ang.cos();
                }
                block[v * 8 + x] = 0.5 * C[v] * sum;
            }
        }
    }
    struct BitWriter {
        buf: Vec<u8>,
        acc: u32,
        bits: u8,
    }
    impl BitWriter {
        fn put_bits(&mut self, val: u16, n: u8) {
            for i in (0..n).rev() {
                self.acc = (self.acc << 1) | (((val >> i) & 1) as u32);
                self.bits += 1;
                if self.bits == 8 {
                    let b = self.acc as u8;
                    self.buf.push(b);
                    if b == 0xFF {
                        self.buf.push(0x00);
                    }
                    self.acc = 0;
                    self.bits = 0;
                }
            }
        }
        fn flush(&mut self) {
            if self.bits > 0 {
                let pad = 8 - self.bits;
                self.put_bits((1u16 << pad) - 1, pad);
            }
        }
    }
    fn vli(val: i32) -> (u8, u16) {
        if val == 0 {
            return (0, 0);
        }
        let abs = val.abs() as u32;
        let bits = (32 - abs.leading_zeros()) as u8;
        let code = if val > 0 {
            val as u16
        } else {
            ((val - 1) & ((1i32 << bits) - 1)) as u16
        };
        (bits, code)
    }
    fn encode_du(
        bw: &mut BitWriter,
        block: &mut [f32; 64],
        qt: &[u8; 64],
        prev_dc: &mut i32,
        dc_h: &[(u16, u8); 256],
        ac_h: &[(u16, u8); 256],
    ) {
        fdct8x8(block);
        let mut q = [0i32; 64];
        for i in 0..64 {
            let zi = ZIGZAG[i];
            q[i] = (block[zi] / qt[zi] as f32).round() as i32;
        }
        let diff = q[0] - *prev_dc;
        *prev_dc = q[0];
        let (dc_cat, dc_bits) = vli(diff);
        let (hc, hl) = dc_h[dc_cat as usize];
        bw.put_bits(hc, hl);
        if dc_cat > 0 {
            bw.put_bits(dc_bits, dc_cat);
        }
        let mut end = 63usize;
        while end > 0 && q[end] == 0 {
            end -= 1;
        }
        let mut run = 0u8;
        for &val in &q[1..=end] {
            if val == 0 {
                run += 1;
                if run == 16 {
                    let (hc, hl) = ac_h[0xF0];
                    bw.put_bits(hc, hl);
                    run = 0;
                }
            } else {
                let (cat, bits) = vli(val);
                let sym = ((run << 4) | cat) as usize;
                let (hc, hl) = ac_h[sym];
                bw.put_bits(hc, hl);
                bw.put_bits(bits, cat);
                run = 0;
            }
        }
        if end < 63 {
            let (hc, hl) = ac_h[0x00];
            bw.put_bits(hc, hl);
        }
    }

    let y_qt = scale_qt(&STD_Y_QT, quality);
    let c_qt = scale_qt(&STD_C_QT, quality);
    let y_dc_h = build_huff(&Y_DC_BITS, &Y_DC_VALS);
    let c_dc_h = build_huff(&C_DC_BITS, &C_DC_VALS);
    let y_ac_h = build_huff(&Y_AC_BITS, &Y_AC_VALS);
    let c_ac_h = build_huff(&C_AC_BITS, &C_AC_VALS);

    let mut bw = BitWriter { buf: Vec::with_capacity((width * height) as usize / 2 + 1024), acc: 0, bits: 0 };
    bw.buf.extend_from_slice(&[0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10]);
    bw.buf.extend_from_slice(b"JFIF\0\x01\x01\x00\x00\x01\x00\x01\x00\x00");
    for (id, qt) in [(0u8, &y_qt), (1u8, &c_qt)] {
        bw.buf.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x43, id]);
        for &zi in &ZIGZAG {
            bw.buf.push(qt[zi]);
        }
    }
    bw.buf.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x11, 0x08]);
    bw.buf.extend_from_slice(&(height as u16).to_be_bytes());
    bw.buf.extend_from_slice(&(width as u16).to_be_bytes());
    bw.buf.extend_from_slice(&[3, 1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1]);
    for (class_id, bits, vals) in [
        (0x00u8, &Y_DC_BITS[..], &Y_DC_VALS[..]),
        (0x10u8, &Y_AC_BITS[..], &Y_AC_VALS[..]),
        (0x01u8, &C_DC_BITS[..], &C_DC_VALS[..]),
        (0x11u8, &C_AC_BITS[..], &C_AC_VALS[..]),
    ] {
        let len = (2 + 1 + 16 + vals.len()) as u16;
        bw.buf.extend_from_slice(&[0xFF, 0xC4]);
        bw.buf.extend_from_slice(&len.to_be_bytes());
        bw.buf.push(class_id);
        bw.buf.extend_from_slice(bits);
        bw.buf.extend_from_slice(vals);
    }
    bw.buf.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x0C, 3, 1, 0x00, 2, 0x11, 3, 0x11, 0x00, 0x3F, 0x00]);

    let w = width as usize;
    let h = height as usize;
    let (mut dc_y, mut dc_cb, mut dc_cr) = (0i32, 0i32, 0i32);
    let (mut by, mut bcb, mut bcr) = ([0.0_f32; 64], [0.0_f32; 64], [0.0_f32; 64]);
    let mut gy = 0usize;
    while gy < h {
        let mut gx = 0usize;
        while gx < w {
            for dy in 0..8 {
                let sy = (gy + dy).min(h - 1);
                for dx in 0..8 {
                    let sx = (gx + dx).min(w - 1);
                    let i = (sy * w + sx) * 4;
                    let r = rgba[i] as f32;
                    let g = rgba[i + 1] as f32;
                    let b = rgba[i + 2] as f32;
                    let idx = dy * 8 + dx;
                    by[idx] = 0.299 * r + 0.587 * g + 0.114 * b - 128.0;
                    bcb[idx] = -0.168736 * r - 0.331264 * g + 0.5 * b;
                    bcr[idx] = 0.5 * r - 0.418688 * g - 0.081312 * b;
                }
            }
            encode_du(&mut bw, &mut by, &y_qt, &mut dc_y, &y_dc_h, &y_ac_h);
            encode_du(&mut bw, &mut bcb, &c_qt, &mut dc_cb, &c_dc_h, &c_ac_h);
            encode_du(&mut bw, &mut bcr, &c_qt, &mut dc_cr, &c_dc_h, &c_ac_h);
            gx += 8;
        }
        gy += 8;
    }
    bw.flush();
    bw.buf.extend_from_slice(&[0xFF, 0xD9]);
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(out, &bw.buf).map_err(|e| format!("Failed writing JPEG: {e}"))?;
    Ok(bw.buf.len() as u64)
}

pub fn encode_base64(input: &[u8]) -> String {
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

/// Returns Vane Capture's default save directory (`%USERPROFILE%\Pictures\Vane Captures`
/// with fallback to `%APPDATA%\Vane\captures`), creating it if missing.
pub fn vane_captures_dir() -> std::path::PathBuf {
    let base = std::env::var_os("USERPROFILE")
        .map(|p| std::path::PathBuf::from(p).join("Pictures").join("Vane Captures"))
        .or_else(|| {
            std::env::var_os("APPDATA")
                .map(|p| std::path::PathBuf::from(p).join("Vane").join("captures"))
        })
        .unwrap_or_else(|| std::path::PathBuf::from("captures"));
    let _ = std::fs::create_dir_all(&base);
    base
}

/// Saves RGBA8 pixels as a PNG file, returning the written byte count.
pub fn save_rgba_as_png(
    rgba: &[u8],
    width: u32,
    height: u32,
    out: &std::path::Path,
) -> Result<u64, String> {
    if width == 0 || height == 0 || rgba.len() != (width as usize) * (height as usize) * 4 {
        return Err("Invalid RGBA buffer for PNG export.".to_string());
    }
    let img = image::RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| "Could not construct RGBA image.".to_string())?;
    let mut bytes = Vec::new();
    let mut cur = std::io::Cursor::new(&mut bytes);
    img.write_to(&mut cur, image::ImageFormat::Png)
        .map_err(|e| format!("PNG encode failed: {e}"))?;
    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(out, &bytes).map_err(|e| format!("Failed writing PNG: {e}"))?;
    Ok(bytes.len() as u64)
}

/// Saves RGBA8 pixels into a valid single-page PDF 1.4 document using an embedded
/// `/DeviceRGB` image XObject, returning the written byte count.
pub fn save_rgba_as_pdf(
    rgba: &[u8],
    width: u32,
    height: u32,
    out: &std::path::Path,
) -> Result<u64, String> {
    if width == 0 || height == 0 || rgba.len() != (width as usize) * (height as usize) * 4 {
        return Err("Invalid RGBA buffer for PDF export.".to_string());
    }
    let mut rgb = Vec::with_capacity((width as usize) * (height as usize) * 3);
    for px in rgba.chunks_exact(4) {
        rgb.push(px[0]);
        rgb.push(px[1]);
        rgb.push(px[2]);
    }
    let pt_w = (width as f64 * 0.75).max(72.0);
    let pt_h = (height as f64 * 0.75).max(72.0);
    let content = format!("q\n{pt_w:.2} 0 0 {pt_h:.2} 0 0 cm\n/Im0 Do\nQ\n");

    let mut pdf = Vec::with_capacity(rgb.len() + 1024);
    let mut offsets: Vec<usize> = vec![0];
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    offsets.push(pdf.len());
    pdf.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");

    offsets.push(pdf.len());
    pdf.extend_from_slice(b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n");

    offsets.push(pdf.len());
    pdf.extend_from_slice(
        format!(
            "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {pt_w:.2} {pt_h:.2}] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >>\nendobj\n"
        )
        .as_bytes(),
    );

    offsets.push(pdf.len());
    pdf.extend_from_slice(
        format!(
            "4 0 obj\n<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length {} >>\nstream\n",
            rgb.len()
        )
        .as_bytes(),
    );
    pdf.extend_from_slice(&rgb);
    pdf.extend_from_slice(b"\nendstream\nendobj\n");

    offsets.push(pdf.len());
    pdf.extend_from_slice(
        format!(
            "5 0 obj\n<< /Length {} >>\nstream\n{content}endstream\nendobj\n",
            content.len()
        )
        .as_bytes(),
    );

    let xref_pos = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len()).as_bytes());
    for off in offsets.iter().skip(1) {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n",
            offsets.len()
        )
        .as_bytes(),
    );

    if let Some(parent) = out.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(out, &pdf).map_err(|e| format!("Failed writing PDF: {e}"))?;
    Ok(pdf.len() as u64)
}

/// Reads `(width, height)` from raw PNG header bytes (returns `(0, 0)` for unknown formats).
pub fn read_image_dims_from_bytes(bytes: &[u8]) -> (u32, u32) {
    if bytes.len() >= 24 && &bytes[0..8] == b"\x89PNG\r\n\x1a\n" {
        let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        return (w, h);
    }
    // Minimal JPEG SOF0/SOF2 marker scan
    if bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        let mut i = 2usize;
        while i + 9 < bytes.len() {
            if bytes[i] != 0xFF {
                i += 1;
                continue;
            }
            let m = bytes[i + 1];
            if m == 0xD8 || m == 0xD9 {
                i += 2;
                continue;
            }
            let seg_len = u16::from_be_bytes([bytes[i + 2], bytes[i + 3]]) as usize;
            if (m == 0xC0 || m == 0xC2) && i + 9 < bytes.len() {
                let h = u16::from_be_bytes([bytes[i + 5], bytes[i + 6]]) as u32;
                let w = u16::from_be_bytes([bytes[i + 7], bytes[i + 8]]) as u32;
                return (w, h);
            }
            if seg_len < 2 {
                break;
            }
            i += 2 + seg_len;
        }
    }
    (0, 0)
}

/// Copies an existing PNG image file on disk into the Windows clipboard as CF_DIB.
pub fn copy_image_file_to_clipboard(path: &std::path::Path) -> Result<(), String> {
    let img = image::open(path)
        .map_err(|e| format!("Could not read image {}: {e}", path.display()))?
        .to_rgba8();
    let (w, h) = img.dimensions();
    copy_rgba_to_windows_clipboard(img.as_raw(), w, h)
}

/// Builds a compact cached `data:image/...;base64,...` thumbnail URI for `vane://captures`.
/// PNGs are resized proportionally to `max_w`; JPEGs pass through as base64 up to 1.5 MB.
pub fn build_capture_thumbnail_data_uri(path: &std::path::Path, max_w: u32) -> Option<String> {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};

    let meta = std::fs::metadata(path).ok()?;
    let mtime = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let key = (path.to_string_lossy().to_string(), mtime, meta.len(), max_w);

    static THUMB_CACHE: OnceLock<Mutex<HashMap<(String, u64, u64, u32), String>>> = OnceLock::new();
    let cache = THUMB_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cache.lock() {
        if let Some(hit) = guard.get(&key) {
            return Some(hit.clone());
        }
    }

    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let uri = if ext == "png" {
        let img = image::open(path).ok()?;
        let (w, h) = (img.width(), img.height());
        let scaled = if w > max_w && max_w > 0 {
            let nh = ((h as f64) * (max_w as f64 / w as f64)).round().max(1.0) as u32;
            img.resize_exact(max_w, nh, image::imageops::FilterType::Triangle)
        } else {
            img
        };
        let mut bytes = Vec::new();
        let mut cur = std::io::Cursor::new(&mut bytes);
        scaled.write_to(&mut cur, image::ImageFormat::Png).ok()?;
        format!("data:image/png;base64,{}", encode_base64(&bytes))
    } else if (ext == "jpg" || ext == "jpeg") && meta.len() <= 1_572_864 {
        let bytes = std::fs::read(path).ok()?;
        format!("data:image/jpeg;base64,{}", encode_base64(&bytes))
    } else {
        return None;
    };

    if let Ok(mut guard) = cache.lock() {
        if guard.len() > 96 {
            guard.clear();
        }
        guard.insert(key, uri.clone());
    }
    Some(uri)
}

/// Reads the active Windows desktop wallpaper image bytes (outside the browser window).
/// Falls back to `%APPDATA%\Microsoft\Windows\Themes\TranscodedWallpaper` when Spotlight/Slideshow
/// leaves `SPI_GETDESKWALLPAPER` empty or pointing to an unreadable cache path.
pub fn read_windows_desktop_wallpaper_bytes() -> Option<(String, Vec<u8>)> {
    #[cfg(windows)]
    {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;
        use std::path::PathBuf;
        use std::time::UNIX_EPOCH;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SystemParametersInfoW, SPI_GETDESKWALLPAPER,
        };

        let mut candidates: Vec<PathBuf> = Vec::with_capacity(2);
        let mut buf = [0u16; 520];
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETDESKWALLPAPER,
                buf.len() as u32,
                buf.as_mut_ptr() as *mut core::ffi::c_void,
                0,
            )
        };
        if ok != 0 {
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            if end > 0 {
                candidates.push(PathBuf::from(OsString::from_wide(&buf[..end])));
            }
        }
        if let Some(appdata) = std::env::var_os("APPDATA") {
            candidates.push(
                PathBuf::from(appdata)
                    .join("Microsoft")
                    .join("Windows")
                    .join("Themes")
                    .join("TranscodedWallpaper"),
            );
        }

        const MAX_WALLPAPER_BYTES: u64 = 32 * 1024 * 1024;
        for path in candidates {
            let Ok(meta) = std::fs::metadata(&path) else {
                continue;
            };
            if !meta.is_file() || meta.len() == 0 || meta.len() > MAX_WALLPAPER_BYTES {
                continue;
            }
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let key = format!("{}|{}|{mtime}", path.to_string_lossy(), meta.len());
            return Some((key, bytes));
        }
        None
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Returns the virtual desktop bounding rectangle `(origin_x, origin_y, width, height)` in physical pixels.
pub fn desktop_primary_screen_bounds() -> (f32, f32, f32, f32) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetSystemMetrics, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN,
            SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
        };
        unsafe {
            let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
            let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
            let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            if vw > 0 && vh > 0 {
                return (vx as f32, vy as f32, vw as f32, vh as f32);
            }
            let pw = GetSystemMetrics(SM_CXSCREEN).max(1920);
            let ph = GetSystemMetrics(SM_CYSCREEN).max(1080);
            (0.0, 0.0, pw as f32, ph as f32)
        }
    }
    #[cfg(not(windows))]
    {
        (0.0, 0.0, 1920.0, 1080.0)
    }
}

/// Reads the OS solid desktop background RGB color for fallback when no wallpaper image exists.
pub fn desktop_fallback_rgb() -> [u8; 3] {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Graphics::Gdi::{GetSysColor, COLOR_DESKTOP};
        let colorref = unsafe { GetSysColor(COLOR_DESKTOP) };
        [
            (colorref & 0xFF) as u8,
            ((colorref >> 8) & 0xFF) as u8,
            ((colorref >> 16) & 0xFF) as u8,
        ]
    }
    #[cfg(not(windows))]
    {
        [0x1E, 0x3A, 0x5F]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_rgba_to_valid_png_and_pdf() {
        let rgba = vec![0x33u8, 0x66, 0xCC, 0xFF, 0xEE, 0x44, 0x22, 0xFF, 0x11, 0xAA, 0x88, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];
        let tmp = std::env::temp_dir().join("vane_capture_test");
        let _ = std::fs::create_dir_all(&tmp);
        let png_path = tmp.join("sample.png");
        let pdf_path = tmp.join("sample.pdf");

        let png_sz = save_rgba_as_png(&rgba, 2, 2, &png_path).unwrap();
        assert!(png_sz > 24);
        let png_bytes = std::fs::read(&png_path).unwrap();
        assert_eq!(read_image_dims_from_bytes(&png_bytes), (2, 2));

        let thumb = build_capture_thumbnail_data_uri(&png_path, 380).unwrap();
        assert!(thumb.starts_with("data:image/png;base64,"));

        let pdf_sz = save_rgba_as_pdf(&rgba, 2, 2, &pdf_path).unwrap();
        assert!(pdf_sz > 100);
        let pdf_bytes = std::fs::read(&pdf_path).unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-1.4"));
        assert!(pdf_bytes.ends_with(b"%%EOF\n"));

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn encodes_rgba_to_valid_jpeg_with_matching_dims() {
        let w = 12u32;
        let h = 10u32;
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                rgba.push((x * 20) as u8);
                rgba.push((y * 24) as u8);
                rgba.push(140);
                rgba.push(255);
            }
        }
        let tmp = std::env::temp_dir().join("vane_capture_test_jpg");
        let _ = std::fs::create_dir_all(&tmp);
        let jpg_path = tmp.join("sample.jpg");
        let sz = save_rgba_as_jpeg(&rgba, w, h, &jpg_path, 88).unwrap();
        assert!(sz > 200);
        let bytes = std::fs::read(&jpg_path).unwrap();
        assert_eq!(&bytes[0..2], &[0xFF, 0xD8]);
        assert_eq!(&bytes[bytes.len() - 2..], &[0xFF, 0xD9]);
        assert_eq!(read_image_dims_from_bytes(&bytes), (w, h));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn desktop_screen_bounds_are_positive() {
        let (_x, _y, w, h) = desktop_primary_screen_bounds();
        assert!(w > 0.0 && h > 0.0, "expected positive desktop bounds, got {w}x{h}");
    }
}
