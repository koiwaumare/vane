use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

#[derive(Debug, Clone)]
pub struct FaviconImage {
    pub host: String,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub struct FaviconLoader {
    tx: Sender<String>,
    rx: Receiver<FaviconImage>,
    queued: Arc<Mutex<HashSet<String>>>,
}

impl FaviconLoader {
    pub fn new(cache_dir: PathBuf, repaint: Arc<dyn Fn() + Send + Sync>) -> Self {
        let _ = fs::create_dir_all(&cache_dir);
        let (req_tx, req_rx) = mpsc::channel::<String>();
        let (res_tx, res_rx) = mpsc::channel::<FaviconImage>();
        let queued = Arc::new(Mutex::new(HashSet::new()));

        thread::spawn(move || {
            while let Ok(host) = req_rx.recv() {
                if let Some(img) = load_or_fetch_favicon(&cache_dir, &host) {
                    if res_tx.send(img).is_ok() {
                        (repaint)();
                    }
                }
            }
        });

        Self {
            tx: req_tx,
            rx: res_rx,
            queued,
        }
    }

    pub fn request(&self, host: &str) {
        let clean = sanitize_host(host);
        if clean.is_empty() {
            return;
        }
        if let Ok(mut guard) = self.queued.lock() {
            if !guard.insert(clean.clone()) {
                return;
            }
        }
        let _ = self.tx.send(clean);
    }

    pub fn poll(&self) -> Vec<FaviconImage> {
        let mut out = Vec::new();
        while let Ok(img) = self.rx.try_recv() {
            out.push(img);
        }
        out
    }
}

pub fn sanitize_host(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.contains('/') || lower.contains('\\') || lower.contains("..") {
        return String::new();
    }
    let host = lower.strip_prefix("www.").unwrap_or(&lower);
    if !host
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
    {
        return String::new();
    }
    if host.contains('.')
        && !host.starts_with('.')
        && !host.ends_with('.')
        && host.len() <= 120
    {
        host.to_string()
    } else {
        String::new()
    }
}

fn load_or_fetch_favicon(cache_dir: &PathBuf, host: &str) -> Option<FaviconImage> {
    let cache_path = cache_dir.join(format!("{host}.png"));
    let png_bytes = if let Ok(bytes) = fs::read(&cache_path) {
        if bytes.len() > 32 {
            Some(bytes)
        } else {
            None
        }
    } else {
        None
    };

    let bytes = match png_bytes {
        Some(b) => b,
        None => {
            let fetched = fetch_favicon_png_os(host)?;
            if fetched.len() > 32 {
                let _ = fs::write(&cache_path, &fetched);
                fetched
            } else {
                return None;
            }
        }
    };

    decode_png_to_rgba(host, &bytes)
}

fn decode_png_to_rgba(host: &str, bytes: &[u8]) -> Option<FaviconImage> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?;
    let resized = if img.width() == 32 && img.height() == 32 {
        img.to_rgba8()
    } else {
        img.resize_exact(32, 32, image::imageops::FilterType::Triangle)
            .to_rgba8()
    };
    Some(FaviconImage {
        host: host.to_string(),
        width: resized.width(),
        height: resized.height(),
        rgba: resized.into_raw(),
    })
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

#[cfg(windows)]
fn fetch_favicon_png_os(host: &str) -> Option<Vec<u8>> {
    use core::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_FLAG_SECURE,
    };

    let ua = to_wide_null("Vane/0.7");
    let srv = to_wide_null("www.google.com");
    let verb = to_wide_null("GET");
    let path = to_wide_null(&format!("/s2/favicons?domain={host}&sz=64"));

    let mut body = Vec::new();
    unsafe {
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if session.is_null() {
            return None;
        }
        let _ = WinHttpSetTimeouts(session, 2500, 2500, 2500, 2500);

        let conn = WinHttpConnect(session, srv.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return None;
        }

        let req = WinHttpOpenRequest(
            conn,
            verb.as_ptr(),
            path.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return None;
        }

        let ok = WinHttpSendRequest(req, ptr::null(), 0, ptr::null(), 0, 0, 0) != 0
            && WinHttpReceiveResponse(req, ptr::null_mut()) != 0;

        if ok {
            let mut avail: u32 = 0;
            loop {
                if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                    break;
                }
                let to_read = avail.min(32 * 1024);
                let start = body.len();
                body.resize(start + to_read as usize, 0);
                let mut read: u32 = 0;
                if WinHttpReadData(
                    req,
                    body[start..].as_mut_ptr() as *mut core::ffi::c_void,
                    to_read,
                    &mut read,
                ) == 0
                {
                    body.truncate(start);
                    break;
                }
                body.truncate(start + read as usize);
                if read == 0 || body.len() > 256 * 1024 {
                    break;
                }
            }
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
    }

    if body.len() >= 8 && &body[..8] == b"\x89PNG\r\n\x1a\n" {
        Some(body)
    } else {
        None
    }
}

#[cfg(not(windows))]
fn fetch_favicon_png_os(_host: &str) -> Option<Vec<u8>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_hosts_safely() {
        assert_eq!(sanitize_host("WWW.YouTube.COM"), "youtube.com");
        assert_eq!(sanitize_host("rust-lang.org"), "rust-lang.org");
        assert_eq!(sanitize_host("not_a_host"), "");
        assert_eq!(sanitize_host("../evil"), "");
    }
}
