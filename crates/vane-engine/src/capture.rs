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
}
