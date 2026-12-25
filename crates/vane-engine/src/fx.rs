//! Lightweight background live currency exchange rate fetcher for Vane Command.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

pub struct FxRatesFetcher {
    tx: Sender<()>,
    rx: Receiver<Vec<(String, f64)>>,
}

impl FxRatesFetcher {
    pub fn new(repaint: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<()>();
        let (res_tx, res_rx) = mpsc::channel::<Vec<(String, f64)>>();

        thread::spawn(move || {
            while req_rx.recv().is_ok() {
                while req_rx.try_recv().is_ok() {}
                let raw = fetch_fx_json();
                if let Some(rates) = parse_fx_rates_json(&raw) {
                    if res_tx.send(rates).is_ok() {
                        (repaint)();
                    }
                }
            }
        });

        Self {
            tx: req_tx,
            rx: res_rx,
        }
    }

    pub fn request_refresh(&self) {
        let _ = self.tx.send(());
    }

    pub fn poll(&self) -> Option<Vec<(String, f64)>> {
        let mut latest = None;
        while let Ok(v) = self.rx.try_recv() {
            latest = Some(v);
        }
        latest
    }
}

pub fn parse_fx_rates_json(raw: &str) -> Option<Vec<(String, f64)>> {
    let val: serde_json::Value = serde_json::from_str(raw).ok()?;
    let obj = val.get("rates")?.as_object()?;
    let mut out = Vec::with_capacity(obj.len());
    for (k, v) in obj {
        if let Some(num) = v.as_f64() {
            if num > 0.0 && num.is_finite() {
                out.push((k.to_ascii_uppercase(), num));
            }
        }
    }
    if out.is_empty() {
        None
    } else {
        Some(out)
    }
}

#[cfg(windows)]
fn fetch_fx_json() -> String {
    use core::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_FLAG_SECURE,
    };

    let ua: Vec<u16> = "VaneBrowser/1.2\0".encode_utf16().collect();
    let host: Vec<u16> = "open.er-api.com\0".encode_utf16().collect();
    let verb: Vec<u16> = "GET\0".encode_utf16().collect();
    let path: Vec<u16> = "/v6/latest/USD\0".encode_utf16().collect();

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
            return String::new();
        }
        let _ = WinHttpSetTimeouts(session, 3000, 3000, 3000, 4000);
        let conn = WinHttpConnect(session, host.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if !conn.is_null() {
            let req = WinHttpOpenRequest(
                conn,
                verb.as_ptr(),
                path.as_ptr(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                WINHTTP_FLAG_SECURE,
            );
            if !req.is_null() {
                if WinHttpSendRequest(req, ptr::null(), 0, ptr::null(), 0, 0, 0) != 0
                    && WinHttpReceiveResponse(req, ptr::null_mut()) != 0
                {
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
                        if read == 0 || body.len() > 64 * 1024 {
                            break;
                        }
                    }
                }
                WinHttpCloseHandle(req);
            }
            WinHttpCloseHandle(conn);
        }
        WinHttpCloseHandle(session);
    }
    String::from_utf8_lossy(&body).into_owned()
}

#[cfg(not(windows))]
fn fetch_fx_json() -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_open_er_api_rates() {
        let sample = r#"{"result":"success","rates":{"USD":1,"IDR":16150.5,"EUR":0.92}}"#;
        let rates = parse_fx_rates_json(sample).unwrap();
        assert_eq!(rates.len(), 3);
        assert!(rates.iter().any(|(c, r)| c == "IDR" && (*r - 16150.5).abs() < 0.01));
    }
}
