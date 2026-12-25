use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use vane_core::SearchEngine;

#[derive(Debug, Clone)]
pub struct SuggestResult {
    pub request_id: u64,
    pub query: String,
    pub items: Vec<String>,
}

struct SuggestRequest {
    request_id: u64,
    engine: SearchEngine,
    query: String,
}

pub struct SearchSuggester {
    tx: Sender<SuggestRequest>,
    rx: Receiver<SuggestResult>,
}

impl SearchSuggester {
    pub fn new(repaint: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<SuggestRequest>();
        let (res_tx, res_rx) = mpsc::channel::<SuggestResult>();

        thread::spawn(move || {
            while let Ok(first) = req_rx.recv() {
                // Coalesce burst typing: keep only the newest pending request.
                let mut latest = first;
                while let Ok(newer) = req_rx.try_recv() {
                    latest = newer;
                }
                let q = latest.query.trim().to_string();
                let items = if should_fetch_live(&q) {
                    fetch_suggestions_os(latest.engine, &q)
                } else {
                    Vec::new()
                };
                if res_tx
                    .send(SuggestResult {
                        request_id: latest.request_id,
                        query: q,
                        items,
                    })
                    .is_ok()
                {
                    (repaint)();
                }
            }
        });

        Self {
            tx: req_tx,
            rx: res_rx,
        }
    }

    pub fn request(&self, request_id: u64, engine: SearchEngine, query: String) {
        let _ = self.tx.send(SuggestRequest {
            request_id,
            engine,
            query,
        });
    }

    pub fn poll(&self) -> Option<SuggestResult> {
        let mut latest = None;
        while let Ok(item) = self.rx.try_recv() {
            latest = Some(item);
        }
        latest
    }
}

pub fn should_fetch_live(query: &str) -> bool {
    let q = query.trim();
    if q.len() < 2 {
        return false;
    }
    let low = q.to_ascii_lowercase();
    if low.starts_with("http://")
        || low.starts_with("https://")
        || low.starts_with("vane://")
        || low.starts_with("about:")
    {
        return false;
    }
    if !q.contains(' ') && q.contains('.') && !q.ends_with('.') {
        return false;
    }
    true
}

pub fn percent_encode_query(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            b' ' => out.push('+'),
            _ => {
                out.push('%');
                out.push(hex_upper(b >> 4));
                out.push(hex_upper(b & 0x0F));
            }
        }
    }
    out
}

fn hex_upper(n: u8) -> char {
    match n {
        0..=9 => (b'0' + n) as char,
        _ => (b'A' + (n - 10)) as char,
    }
}

pub fn parse_opensearch_suggestions(raw: &str, original_query: &str) -> Vec<String> {
    let val: serde_json::Value = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    let Some(suggestions) = arr.get(1).and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let orig_low = original_query.trim().to_ascii_lowercase();
    let mut out = Vec::new();
    for entry in suggestions {
        let Some(text) = entry.as_str() else {
            continue;
        };
        let clean = text.trim();
        if clean.is_empty() {
            continue;
        }
        let low = clean.to_ascii_lowercase();
        if low == orig_low || out.iter().any(|x: &String| x.to_ascii_lowercase() == low) {
            continue;
        }
        out.push(clean.to_string());
        if out.len() >= 5 {
            break;
        }
    }
    out
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

#[cfg(windows)]
fn fetch_suggestions_os(engine: SearchEngine, query: &str) -> Vec<String> {
    use core::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_FLAG_SECURE,
    };

    let enc = percent_encode_query(query);
    let (host, path) = match engine {
        SearchEngine::DuckDuckGo => ("duckduckgo.com", format!("/ac/?q={enc}&type=list")),
        _ => (
            "suggestqueries.google.com",
            format!("/complete/search?client=firefox&hl=en&q={enc}"),
        ),
    };

    let ua = to_wide_null("Vane/0.7");
    let host_w = to_wide_null(host);
    let verb_w = to_wide_null("GET");
    let path_w = to_wide_null(&path);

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
            return Vec::new();
        }
        let _ = WinHttpSetTimeouts(session, 1500, 1500, 1500, 1500);

        let conn = WinHttpConnect(session, host_w.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Vec::new();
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
            return Vec::new();
        }

        let ok = WinHttpSendRequest(req, ptr::null(), 0, ptr::null(), 0, 0, 0) != 0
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
                if read == 0 || body.len() > 64 * 1024 {
                    break;
                }
            }
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
    }

    let text = String::from_utf8_lossy(&body);
    parse_opensearch_suggestions(&text, query)
}

#[cfg(not(windows))]
fn fetch_suggestions_os(_engine: SearchEngine, _query: &str) -> Vec<String> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_queries_and_filters_urls() {
        assert_eq!(percent_encode_query("rust lang 2026"), "rust+lang+2026");
        assert_eq!(percent_encode_query("c++ & rust"), "c%2B%2B+%26+rust");
        assert!(!should_fetch_live("a"));
        assert!(!should_fetch_live("https://example.com"));
        assert!(!should_fetch_live("example.com"));
        assert!(should_fetch_live("rust browser"));
    }

    #[test]
    fn parses_opensearch_json_and_dedupes() {
        let raw = r#"["rust",["rust","rust lang","Rust Lang","rust cargo","rust webview","rust egui","extra","sixth"]]"#;
        let parsed = parse_opensearch_suggestions(raw, "rust");
        assert_eq!(
            parsed,
            vec!["rust lang", "rust cargo", "rust webview", "rust egui", "extra"]
        );
        assert!(parse_opensearch_suggestions("not json", "rust").is_empty());
    }
}
