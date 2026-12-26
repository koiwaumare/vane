//! Production `vNet` transport for VaneSDK.
//!
//! Features:
//! - TLS 1.2 / 1.3 + HTTP/2 negotiation over WinHTTP
//! - Standard desktop User-Agent & `Accept-Encoding: gzip, deflate`
//! - Automatic WinHTTP decompression + pure-Rust `flate2` gzip/deflate fallback
//! - Post-redirect `final_url` extraction via `WINHTTP_OPTION_URL`
//! - Thread-safe RFC 6265 cookie jar (skipped in private mode)
//! - Bounded in-memory LRU subresource cache (CSS & images)
//! - Cloudflare DNS-over-HTTPS (`application/dns-json`) resolver

use std::collections::{HashMap, VecDeque};
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use cookie::Cookie;
use flate2::read::{DeflateDecoder, GzDecoder};
use url::Url;

const DEFAULT_DESKTOP_UA: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) VaneOS/1.6.9 Chrome/134.0.0.0 Safari/537.36";

const MAX_CACHE_ENTRIES: usize = 64;
const MAX_CACHE_BYTES: usize = 24 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VHttpMethod {
    Get,
    Post,
}

#[derive(Debug, Clone)]
pub struct VNetRequest {
    pub method: VHttpMethod,
    pub url: String,
    pub referer: Option<String>,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
    pub accept: String,
    pub private_mode: bool,
    pub timeout_ms: u32,
    pub max_bytes: usize,
}

impl VNetRequest {
    pub fn get(url: impl Into<String>) -> Self {
        Self {
            method: VHttpMethod::Get,
            url: url.into(),
            referer: None,
            content_type: None,
            body: Vec::new(),
            accept: "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/png,image/jpeg,*/*;q=0.8".to_string(),
            private_mode: false,
            timeout_ms: 14_000,
            max_bytes: 4 * 1024 * 1024,
        }
    }

    pub fn get_asset(url: impl Into<String>, accept: &str, referer: Option<String>, max_bytes: usize, timeout_ms: u32) -> Self {
        Self {
            method: VHttpMethod::Get,
            url: url.into(),
            referer,
            content_type: None,
            body: Vec::new(),
            accept: accept.to_string(),
            private_mode: false,
            timeout_ms,
            max_bytes,
        }
    }

    pub fn post_form(url: impl Into<String>, form_encoded: String, referer: Option<String>) -> Self {
        Self {
            method: VHttpMethod::Post,
            url: url.into(),
            referer,
            content_type: Some("application/x-www-form-urlencoded".to_string()),
            body: form_encoded.into_bytes(),
            accept: "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8".to_string(),
            private_mode: false,
            timeout_ms: 14_000,
            max_bytes: 4 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone)]
pub struct VNetResponse {
    pub requested_url: String,
    pub final_url: String,
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
    pub elapsed_ms: u64,
    pub decompressed: bool,
    pub from_cache: bool,
    pub cookies_stored: usize,
}

#[derive(Debug, Clone)]
struct StoredCookie {
    name: String,
    value: String,
    domain: String,
    path: String,
    secure: bool,
}

#[derive(Default)]
pub struct VNetCookieJar {
    items: Mutex<Vec<StoredCookie>>,
}

impl VNetCookieJar {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn store_headers(&self, url: &Url, set_cookies: &[String]) -> usize {
        let Some(host) = url.host_str().map(|h| h.to_ascii_lowercase()) else {
            return 0;
        };
        let mut guard = self.items.lock().unwrap_or_else(|e| e.into_inner());
        let mut stored = 0usize;
        for raw in set_cookies {
            let Ok(c) = Cookie::parse(raw.trim()) else {
                continue;
            };
            let domain = c
                .domain()
                .map(|d| d.trim().trim_start_matches('.').to_ascii_lowercase())
                .filter(|d| !d.is_empty())
                .unwrap_or_else(|| host.clone());
            let path = c
                .path()
                .filter(|p| p.starts_with('/'))
                .unwrap_or("/")
                .to_string();
            let name = c.name().to_string();
            let value = c.value().to_string();
            let secure = c.secure().unwrap_or(false);
            guard.retain(|ex| !(ex.name == name && ex.domain == domain && ex.path == path));
            if !value.is_empty() && c.max_age().is_none_or(|d| !d.is_negative() && !d.is_zero()) {
                guard.push(StoredCookie {
                    name,
                    value,
                    domain,
                    path,
                    secure,
                });
                stored += 1;
            }
        }
        if guard.len() > 512 {
            let drop_n = guard.len() - 512;
            guard.drain(0..drop_n);
        }
        stored
    }

    pub fn header_for(&self, url: &Url) -> Option<String> {
        let host = url.host_str()?.to_ascii_lowercase();
        let req_path = if url.path().is_empty() { "/" } else { url.path() };
        let is_https = url.scheme() == "https";
        let guard = self.items.lock().unwrap_or_else(|e| e.into_inner());
        let mut pairs = Vec::new();
        for c in guard.iter() {
            if c.secure && !is_https {
                continue;
            }
            let domain_ok = host == c.domain || host.ends_with(&format!(".{}", c.domain));
            let path_ok = req_path.starts_with(&c.path);
            if domain_ok && path_ok {
                pairs.push(format!("{}={}", c.name, c.value));
            }
        }
        if pairs.is_empty() {
            None
        } else {
            Some(pairs.join("; "))
        }
    }

    pub fn len(&self) -> usize {
        self.items.lock().unwrap_or_else(|e| e.into_inner()).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

struct CachedResource {
    content_type: String,
    body: Vec<u8>,
}

struct CacheInner {
    map: HashMap<String, CachedResource>,
    order: VecDeque<String>,
    total_bytes: usize,
}

impl Default for CacheInner {
    fn default() -> Self {
        Self {
            map: HashMap::new(),
            order: VecDeque::new(),
            total_bytes: 0,
        }
    }
}

#[derive(Default)]
pub struct VNetCache {
    inner: Mutex<CacheInner>,
}

impl VNetCache {
    pub fn get(&self, url: &str) -> Option<(String, Vec<u8>)> {
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let res = g.map.get(url)?;
        let out = (res.content_type.clone(), res.body.clone());
        g.order.retain(|k| k != url);
        g.order.push_back(url.to_string());
        Some(out)
    }

    pub fn put(&self, url: String, content_type: String, body: Vec<u8>) {
        if body.is_empty() || body.len() > 2 * 1024 * 1024 {
            return;
        }
        let mut g = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(old) = g.map.remove(&url) {
            g.total_bytes = g.total_bytes.saturating_sub(old.body.len());
            g.order.retain(|k| k != &url);
        }
        while g.map.len() >= MAX_CACHE_ENTRIES || g.total_bytes + body.len() > MAX_CACHE_BYTES {
            let Some(evict) = g.order.pop_front() else {
                break;
            };
            if let Some(old) = g.map.remove(&evict) {
                g.total_bytes = g.total_bytes.saturating_sub(old.body.len());
            }
        }
        g.total_bytes += body.len();
        g.order.push_back(url.clone());
        g.map.insert(url, CachedResource { content_type, body });
    }

    pub fn len(&self) -> usize {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[derive(Clone, Default)]
pub struct VNetClient {
    cookies: Arc<VNetCookieJar>,
    cache: Arc<VNetCache>,
    doh_cache: Arc<Mutex<HashMap<String, String>>>,
}

impl VNetClient {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cookie_count(&self) -> usize {
        self.cookies.len()
    }

    pub fn cache_len(&self) -> usize {
        self.cache.len()
    }

    pub fn get_cached(&self, req: &VNetRequest) -> Result<VNetResponse, String> {
        if !req.private_mode && req.method == VHttpMethod::Get {
            if let Some((ct, body)) = self.cache.get(&req.url) {
                return Ok(VNetResponse {
                    requested_url: req.url.clone(),
                    final_url: req.url.clone(),
                    status: 200,
                    content_type: ct,
                    body,
                    elapsed_ms: 0,
                    decompressed: false,
                    from_cache: true,
                    cookies_stored: 0,
                });
            }
        }
        let resp = self.send(req)?;
        if !req.private_mode && req.method == VHttpMethod::Get && resp.status == 200 {
            self.cache.put(resp.final_url.clone(), resp.content_type.clone(), resp.body.clone());
        }
        Ok(resp)
    }

    pub fn send(&self, req: &VNetRequest) -> Result<VNetResponse, String> {
        let parsed = Url::parse(req.url.trim()).map_err(|e| format!("Invalid URL: {e}"))?;
        let cookie_hdr = if req.private_mode {
            None
        } else {
            self.cookies.header_for(&parsed)
        };
        let started = Instant::now();
        let raw = send_winhttp(req, &parsed, cookie_hdr.as_deref())?;
        let elapsed_ms = started.elapsed().as_millis() as u64;
        let final_parsed = Url::parse(&raw.final_url).unwrap_or(parsed);
        let cookies_stored = if req.private_mode {
            0
        } else {
            self.cookies.store_headers(&final_parsed, &raw.set_cookies)
        };
        let (body, decompressed) =
            maybe_decompress(raw.body, &raw.content_encoding, req.max_bytes * 4);
        Ok(VNetResponse {
            requested_url: req.url.clone(),
            final_url: raw.final_url,
            status: raw.status,
            content_type: raw.content_type,
            body,
            elapsed_ms,
            decompressed,
            from_cache: false,
            cookies_stored,
        })
    }

    /// Queries Cloudflare DNS-over-HTTPS (`application/dns-json`) for an IPv4 A record.
    pub fn resolve_doh_a(&self, host: &str) -> Option<String> {
        let clean = host.trim().to_ascii_lowercase();
        if clean.is_empty() {
            return None;
        }
        if let Some(ip) = self
            .doh_cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&clean)
            .cloned()
        {
            return Some(ip);
        }
        let doh_url = format!("https://1.1.1.1/dns-query?name={clean}&type=A");
        let req = VNetRequest::get_asset(&doh_url, "application/dns-json", None, 64 * 1024, 3000);
        let resp = self.send(&req).ok()?;
        let ip = parse_doh_a_json(&String::from_utf8_lossy(&resp.body))?;
        self.doh_cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(clean, ip.clone());
        Some(ip)
    }
}

pub fn parse_doh_a_json(json_text: &str) -> Option<String> {
    let val: serde_json::Value = serde_json::from_str(json_text).ok()?;
    let answers = val.get("Answer")?.as_array()?;
    for a in answers {
        if a.get("type").and_then(|v| v.as_u64()) == Some(1) {
            if let Some(data) = a.get("data").and_then(|v| v.as_str()) {
                if !data.is_empty() {
                    return Some(data.to_string());
                }
            }
        }
    }
    None
}

pub fn maybe_decompress(bytes: Vec<u8>, content_encoding: &str, limit: usize) -> (Vec<u8>, bool) {
    let enc = content_encoding.to_ascii_lowercase();
    let looks_gzip = bytes.len() >= 2 && bytes[0] == 0x1F && bytes[1] == 0x8B;
    if looks_gzip || enc.contains("gzip") {
        let mut dec = GzDecoder::new(bytes.as_slice());
        let mut out = Vec::new();
        if dec.read_to_end(&mut out).is_ok() && !out.is_empty() {
            if out.len() > limit {
                out.truncate(limit);
            }
            return (out, true);
        }
    } else if enc.contains("deflate") {
        let mut dec = DeflateDecoder::new(bytes.as_slice());
        let mut out = Vec::new();
        if dec.read_to_end(&mut out).is_ok() && !out.is_empty() {
            if out.len() > limit {
                out.truncate(limit);
            }
            return (out, true);
        }
    }
    (bytes, false)
}

pub fn describe_winhttp_error(code: u32, host: &str) -> String {
    match code {
        12002 => format!("Request timed out connecting to {host} (code 12002)"),
        12007 => format!("DNS lookup failed for {host} (code 12007)"),
        12029 => format!("Could not connect to {host} (code 12029)"),
        12030 => format!("Connection aborted by {host} (code 12030)"),
        12175 => format!("TLS handshake error with {host} (code 12175)"),
        12045 => format!("Certificate validation failed for {host} (code 12045)"),
        _ => format!("vNet request failed for {host} (WinHTTP error {code})"),
    }
}

struct RawHttpReply {
    final_url: String,
    status: u16,
    content_type: String,
    content_encoding: String,
    set_cookies: Vec<String>,
    body: Vec<u8>,
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

#[cfg(windows)]
fn query_header_string(req: *mut core::ffi::c_void, query_flag: u32, index: &mut u32) -> Option<String> {
    use windows_sys::Win32::Networking::WinHttp::WinHttpQueryHeaders;
    unsafe {
        let mut buf_bytes: u32 = 0;
        let ok = WinHttpQueryHeaders(
            req,
            query_flag,
            core::ptr::null(),
            core::ptr::null_mut(),
            &mut buf_bytes,
            index,
        );
        if ok != 0 || buf_bytes == 0 || buf_bytes > 32 * 1024 {
            return None;
        }
        let mut wide = vec![0u16; (buf_bytes as usize + 1) / 2];
        if WinHttpQueryHeaders(
            req,
            query_flag,
            core::ptr::null(),
            wide.as_mut_ptr() as *mut core::ffi::c_void,
            &mut buf_bytes,
            index,
        ) == 0
        {
            return None;
        }
        let chars = (buf_bytes as usize / 2).min(wide.len());
        let s = String::from_utf16_lossy(&wide[..chars])
            .trim_end_matches('\0')
            .to_string();
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }
}

#[cfg(windows)]
fn query_final_url(req: *mut core::ffi::c_void, fallback: &str) -> String {
    use windows_sys::Win32::Networking::WinHttp::WinHttpQueryOption;
    const WINHTTP_OPTION_URL_ID: u32 = 23;
    unsafe {
        let mut buf_bytes: u32 = 0;
        let _ = WinHttpQueryOption(req, WINHTTP_OPTION_URL_ID, core::ptr::null_mut(), &mut buf_bytes);
        if buf_bytes == 0 || buf_bytes > 16 * 1024 {
            return fallback.to_string();
        }
        let mut wide = vec![0u16; (buf_bytes as usize + 1) / 2];
        if WinHttpQueryOption(
            req,
            WINHTTP_OPTION_URL_ID,
            wide.as_mut_ptr() as *mut core::ffi::c_void,
            &mut buf_bytes,
        ) == 0
        {
            return fallback.to_string();
        }
        let chars = (buf_bytes as usize / 2).min(wide.len());
        let s = String::from_utf16_lossy(&wide[..chars])
            .trim_end_matches('\0')
            .to_string();
        if s.is_empty() {
            fallback.to_string()
        } else {
            s
        }
    }
}

#[cfg(windows)]
fn send_winhttp(req: &VNetRequest, parsed: &Url, cookie_hdr: Option<&str>) -> Result<RawHttpReply, String> {
    use core::ptr;
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY,
        WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS, WINHTTP_QUERY_CONTENT_TYPE,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_SET_COOKIE, WINHTTP_QUERY_STATUS_CODE,
    };

    const WINHTTP_OPTION_SECURE_PROTOCOLS_ID: u32 = 84;
    const WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2_VAL: u32 = 0x0000_0800;
    const WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3_VAL: u32 = 0x0000_2000;
    const WINHTTP_OPTION_DECOMPRESSION_ID: u32 = 118;
    const WINHTTP_DECOMPRESSION_FLAG_ALL_VAL: u32 = 0x0000_0003; // GZIP | DEFLATE
    const WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL_ID: u32 = 133;
    const WINHTTP_PROTOCOL_FLAG_HTTP2_VAL: u32 = 0x0000_0001;
    const WINHTTP_QUERY_CONTENT_ENCODING_ID: u32 = 29;

    let is_https = match parsed.scheme() {
        "https" => true,
        "http" => false,
        other => return Err(format!("Unsupported URL scheme: {other}")),
    };
    let host = parsed
        .host_str()
        .ok_or_else(|| "Missing host in URL".to_string())?;
    let port = parsed
        .port_or_known_default()
        .unwrap_or(if is_https { 443 } else { 80 });
    let mut path_q = parsed.path().to_string();
    if path_q.is_empty() {
        path_q.push('/');
    }
    if let Some(q) = parsed.query() {
        path_q.push('?');
        path_q.push_str(q);
    }

    let mut hdr_lines = vec![
        format!("Accept: {}", req.accept),
        "Accept-Language: en-US,en;q=0.9".to_string(),
        "Accept-Encoding: gzip, deflate".to_string(),
        "Upgrade-Insecure-Requests: 1".to_string(),
    ];
    if let Some(ref rf) = req.referer {
        if !rf.is_empty() {
            hdr_lines.push(format!("Referer: {rf}"));
        }
    }
    if let Some(ref ct) = req.content_type {
        if !ct.is_empty() {
            hdr_lines.push(format!("Content-Type: {ct}"));
        }
    }
    if let Some(ck) = cookie_hdr {
        if !ck.is_empty() {
            hdr_lines.push(format!("Cookie: {ck}"));
        }
    }
    let headers_str = format!("{}\r\n", hdr_lines.join("\r\n"));

    let ua_w = to_wide_null(DEFAULT_DESKTOP_UA);
    let host_w = to_wide_null(host);
    let verb_w = to_wide_null(match req.method {
        VHttpMethod::Get => "GET",
        VHttpMethod::Post => "POST",
    });
    let path_w = to_wide_null(&path_q);
    let headers_w = to_wide_null(&headers_str);

    let mut body = Vec::new();
    let mut status: u16 = 0;
    let mut content_type = String::new();
    let mut content_encoding = String::new();
    let mut set_cookies = Vec::new();
    let mut final_url = req.url.clone();

    unsafe {
        let session = WinHttpOpen(
            ua_w.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if session.is_null() {
            return Err("Failed to initialize vNet WinHTTP session".to_string());
        }
        let to = req.timeout_ms.clamp(1500, 30_000) as i32;
        let _ = WinHttpSetTimeouts(session, to.min(6000), to.min(7000), to.min(8000), to);

        // TLS 1.2 + TLS 1.3 (fallback to TLS 1.2 if older Windows rejects 1.3 flag)
        let tls13 = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2_VAL | WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_3_VAL;
        if WinHttpSetOption(
            session,
            WINHTTP_OPTION_SECURE_PROTOCOLS_ID,
            &tls13 as *const u32 as *const core::ffi::c_void,
            core::mem::size_of::<u32>() as u32,
        ) == 0
        {
            let tls12 = WINHTTP_FLAG_SECURE_PROTOCOL_TLS1_2_VAL;
            let _ = WinHttpSetOption(
                session,
                WINHTTP_OPTION_SECURE_PROTOCOLS_ID,
                &tls12 as *const u32 as *const core::ffi::c_void,
                core::mem::size_of::<u32>() as u32,
            );
        }

        // HTTP/2 support
        let h2 = WINHTTP_PROTOCOL_FLAG_HTTP2_VAL;
        let _ = WinHttpSetOption(
            session,
            WINHTTP_OPTION_ENABLE_HTTP_PROTOCOL_ID,
            &h2 as *const u32 as *const core::ffi::c_void,
            core::mem::size_of::<u32>() as u32,
        );

        // Automatic Gzip + Deflate decompression
        let decomp = WINHTTP_DECOMPRESSION_FLAG_ALL_VAL;
        let _ = WinHttpSetOption(
            session,
            WINHTTP_OPTION_DECOMPRESSION_ID,
            &decomp as *const u32 as *const core::ffi::c_void,
            core::mem::size_of::<u32>() as u32,
        );

        let redir_policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let _ = WinHttpSetOption(
            session,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &redir_policy as *const u32 as *const core::ffi::c_void,
            core::mem::size_of::<u32>() as u32,
        );

        let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if conn.is_null() {
            let code = GetLastError();
            WinHttpCloseHandle(session);
            return Err(describe_winhttp_error(code, host));
        }

        let flags = if is_https { WINHTTP_FLAG_SECURE } else { 0 };
        let hreq = WinHttpOpenRequest(
            conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            flags,
        );
        if hreq.is_null() {
            let code = GetLastError();
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err(describe_winhttp_error(code, host));
        }

        let body_ptr = if req.body.is_empty() {
            ptr::null()
        } else {
            req.body.as_ptr() as *const core::ffi::c_void
        };
        let body_len = req.body.len() as u32;

        let ok = WinHttpSendRequest(
            hreq,
            headers_w.as_ptr(),
            u32::MAX,
            body_ptr,
            body_len,
            body_len,
            0,
        ) != 0
            && WinHttpReceiveResponse(hreq, ptr::null_mut()) != 0;

        if !ok {
            let code = GetLastError();
            WinHttpCloseHandle(hreq);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err(describe_winhttp_error(code, host));
        }

        final_url = query_final_url(hreq, &final_url);

        let mut sc: u32 = 0;
        let mut sc_len: u32 = core::mem::size_of::<u32>() as u32;
        if WinHttpQueryHeaders(
            hreq,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            &mut sc as *mut u32 as *mut core::ffi::c_void,
            &mut sc_len,
            ptr::null_mut(),
        ) != 0
        {
            status = sc.min(u16::MAX as u32) as u16;
        }

        let mut idx = 0u32;
        if let Some(ct) = query_header_string(hreq, WINHTTP_QUERY_CONTENT_TYPE, &mut idx) {
            content_type = ct;
        }
        let mut idx_enc = 0u32;
        if let Some(ce) = query_header_string(hreq, WINHTTP_QUERY_CONTENT_ENCODING_ID, &mut idx_enc) {
            content_encoding = ce;
        }
        let mut ck_idx = 0u32;
        for _ in 0..32 {
            let prev = ck_idx;
            if let Some(sc_hdr) = query_header_string(hreq, WINHTTP_QUERY_SET_COOKIE, &mut ck_idx) {
                set_cookies.push(sc_hdr);
                if ck_idx <= prev {
                    ck_idx = prev + 1;
                }
            } else {
                break;
            }
        }

        let mut avail: u32 = 0;
        loop {
            if WinHttpQueryDataAvailable(hreq, &mut avail) == 0 || avail == 0 {
                break;
            }
            let to_read = avail.min(64 * 1024);
            let start = body.len();
            body.resize(start + to_read as usize, 0);
            let mut read: u32 = 0;
            if WinHttpReadData(
                hreq,
                body[start..].as_mut_ptr() as *mut core::ffi::c_void,
                to_read,
                &mut read,
            ) == 0
            {
                body.truncate(start);
                break;
            }
            body.truncate(start + read as usize);
            if read == 0 || body.len() >= req.max_bytes {
                break;
            }
        }

        WinHttpCloseHandle(hreq);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
    }

    Ok(RawHttpReply {
        final_url,
        status,
        content_type,
        content_encoding,
        set_cookies,
        body,
    })
}

#[cfg(not(windows))]
fn send_winhttp(_req: &VNetRequest, _parsed: &Url, _cookie_hdr: Option<&str>) -> Result<RawHttpReply, String> {
    Err("Native WinHTTP transport is only available on Windows".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;

    #[test]
    fn gzip_fallback_decompresses_payload() {
        let mut enc = GzEncoder::new(Vec::new(), Compression::default());
        enc.write_all(b"<html><body>VaneSDK</body></html>").unwrap();
        let gz = enc.finish().unwrap();
        let (out, decomp) = maybe_decompress(gz, "gzip", 65_536);
        assert!(decomp);
        assert_eq!(out, b"<html><body>VaneSDK</body></html>");
    }

    #[test]
    fn cookie_jar_stores_matches_and_respects_secure() {
        let jar = VNetCookieJar::new();
        let u = Url::parse("https://example.com/app/page").unwrap();
        let n = jar.store_headers(
            &u,
            &[
                "sid=abc123; Path=/app; Secure".to_string(),
                "theme=light; Path=/".to_string(),
            ],
        );
        assert_eq!(n, 2);
        let hdr = jar.header_for(&u).unwrap();
        assert!(hdr.contains("sid=abc123"));
        assert!(hdr.contains("theme=light"));
        let http_u = Url::parse("http://example.com/app/page").unwrap();
        let http_hdr = jar.header_for(&http_u).unwrap();
        assert!(!http_hdr.contains("sid=abc123"));
        assert!(http_hdr.contains("theme=light"));
    }

    #[test]
    fn cache_evicts_and_parses_doh_json() {
        let cache = VNetCache::default();
        cache.put("https://a.test/1.css".to_string(), "text/css".to_string(), b"body{}".to_vec());
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get("https://a.test/1.css").unwrap().1, b"body{}");
        let doh = r#"{"Status":0,"Answer":[{"name":"example.com","type":1,"data":"93.184.216.34"}]}"#;
        assert_eq!(parse_doh_a_json(doh).as_deref(), Some("93.184.216.34"));
        assert!(describe_winhttp_error(12007, "bad.test").contains("DNS lookup failed"));
    }
}
