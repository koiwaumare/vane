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
