use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdblockUpdateStatus {
    pub installed_version: String,
    pub latest_version: Option<String>,
    pub release_url: String,
    pub update_available: bool,
    pub checked_ok: bool,
    pub message: String,
}

impl Default for AdblockUpdateStatus {
    fn default() -> Self {
        Self {
            installed_version: String::new(),
            latest_version: None,
            release_url: "https://github.com/uBlockOrigin/uBOL-home/releases/latest".to_string(),
            update_available: false,
            checked_ok: false,
            message: "Not checked yet".to_string(),
        }
    }
}

pub struct AdblockUpdateChecker {
    tx: Sender<String>,
    rx: Receiver<AdblockUpdateStatus>,
}

impl AdblockUpdateChecker {
    pub fn new(repaint: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<String>();
        let (res_tx, res_rx) = mpsc::channel::<AdblockUpdateStatus>();

        thread::spawn(move || {
            while let Ok(installed) = req_rx.recv() {
                let status = check_latest_ubol_release(&installed);
                if res_tx.send(status).is_ok() {
                    (repaint)();
                }
            }
        });

        Self {
            tx: req_tx,
            rx: res_rx,
        }
    }

    pub fn check(&self, installed_version: String) {
        let _ = self.tx.send(installed_version);
    }

    pub fn poll(&self) -> Option<AdblockUpdateStatus> {
        let mut latest = None;
        while let Ok(item) = self.rx.try_recv() {
            latest = Some(item);
        }
        latest
    }
}

fn parse_version_tuple(raw: &str) -> Vec<u32> {
    raw.trim()
        .trim_start_matches(['v', 'V'])
        .split('.')
        .take_while(|p| !p.is_empty())
        .map(|part| {
            let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse::<u32>().unwrap_or(0)
        })
        .collect()
}

pub fn is_newer_version(installed: &str, latest: &str) -> bool {
    let a = parse_version_tuple(installed);
    let b = parse_version_tuple(latest);
    if b.is_empty() || b.iter().all(|&x| x == 0) {
        return false;
    }
    let max_len = a.len().max(b.len());
    for i in 0..max_len {
        let av = *a.get(i).unwrap_or(&0);
        let bv = *b.get(i).unwrap_or(&0);
        if bv > av {
            return true;
        }
        if bv < av {
            return false;
        }
    }
    false
}

pub fn parse_github_release_json(raw: &str, installed_version: &str) -> AdblockUpdateStatus {
    let default_url = "https://github.com/uBlockOrigin/uBOL-home/releases/latest".to_string();
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return AdblockUpdateStatus {
            installed_version: installed_version.to_string(),
            latest_version: None,
            release_url: default_url,
            update_available: false,
            checked_ok: false,
            message: "Unable to parse release feed (offline or rate limited)".to_string(),
        };
    };

    let Some(tag) = val.get("tag_name").and_then(|v| v.as_str()) else {
        return AdblockUpdateStatus {
            installed_version: installed_version.to_string(),
            latest_version: None,
            release_url: default_url,
            update_available: false,
            checked_ok: false,
            message: "Release info unavailable".to_string(),
        };
    };
    let latest = tag.trim().trim_start_matches(['v', 'V']).to_string();
    let release_url = val
        .get("html_url")
        .and_then(|v| v.as_str())
        .filter(|s| s.starts_with("https://"))
        .unwrap_or(&default_url)
        .to_string();

    let update_available = is_newer_version(installed_version, &latest);
    let message = if installed_version.trim().is_empty() {
        format!("Latest uBlock Origin Lite: v{latest}")
    } else if update_available {
        format!("Update available: v{latest} (installed v{installed_version})")
    } else {
        format!("Up to date (v{installed_version})")
    };

    AdblockUpdateStatus {
        installed_version: installed_version.to_string(),
        latest_version: Some(latest),
        release_url,
        update_available,
        checked_ok: true,
        message,
    }
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

#[cfg(windows)]
fn check_latest_ubol_release(installed_version: &str) -> AdblockUpdateStatus {
    use core::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_FLAG_SECURE,
    };

    let ua = to_wide_null("VaneBrowser/1.0");
    let host_w = to_wide_null("api.github.com");
    let verb_w = to_wide_null("GET");
    let path_w = to_wide_null("/repos/uBlockOrigin/uBOL-home/releases/latest");
    let headers_w = to_wide_null("Accept: application/vnd.github+json\r\n");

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
            return AdblockUpdateStatus {
                installed_version: installed_version.to_string(),
                message: "Network session failed".to_string(),
                ..Default::default()
            };
        }
        let _ = WinHttpSetTimeouts(session, 3500, 3500, 3500, 4000);

        let conn = WinHttpConnect(session, host_w.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return AdblockUpdateStatus {
                installed_version: installed_version.to_string(),
                message: "Could not reach api.github.com".to_string(),
                ..Default::default()
            };
        }

        let req = WinHttpOpenRequest(
            conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return AdblockUpdateStatus {
                installed_version: installed_version.to_string(),
                message: "Failed to build update request".to_string(),
                ..Default::default()
            };
        }

        let hdr_len = (headers_w.len() - 1) as u32;
        let ok = WinHttpSendRequest(req, headers_w.as_ptr(), hdr_len, ptr::null(), 0, 0, 0) != 0
            && WinHttpReceiveResponse(req, ptr::null_mut()) != 0;

        if ok {
            let mut avail: u32 = 0;
            loop {
                if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                    break;
                }
                let to_read = avail.min(16 * 1024);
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
                if read == 0 || body.len() > 128 * 1024 {
                    break;
                }
            }
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
    }

    if body.is_empty() {
        return AdblockUpdateStatus {
            installed_version: installed_version.to_string(),
            message: "Offline — could not check updates".to_string(),
            ..Default::default()
        };
    }

    let text = String::from_utf8_lossy(&body);
    parse_github_release_json(&text, installed_version)
}

#[cfg(not(windows))]
fn check_latest_ubol_release(installed_version: &str) -> AdblockUpdateStatus {
    AdblockUpdateStatus {
        installed_version: installed_version.to_string(),
        message: "Update check supported on Windows".to_string(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_and_parses_release_json() {
        assert!(is_newer_version("2025.1201.1", "2026.1201.0"));
        assert!(is_newer_version("1.50.0", "1.50.1"));
        assert!(!is_newer_version("2026.1220.0", "2026.1220.0"));
        assert!(!is_newer_version("2026.1225.0", "2026.1201.0"));

        let raw = r#"{"tag_name":"v2026.1225.0","html_url":"https://github.com/uBlockOrigin/uBOL-home/releases/tag/v2026.1225.0"}"#;
        let up = parse_github_release_json(raw, "2026.1201.0");
        assert!(up.checked_ok);
        assert!(up.update_available);
        assert_eq!(up.latest_version.as_deref(), Some("2026.1225.0"));
        assert!(up.message.contains("Update available"));

        let cur = parse_github_release_json(raw, "2026.1225.0");
        assert!(cur.checked_ok);
        assert!(!cur.update_available);
        assert!(cur.message.contains("Up to date"));
    }
}
