//! Pure-Rust `vRenderM` Native Backend (Phase-1 migration off WebView2).
//!
//! Fetches HTTP/HTTPS documents directly via WinHTTP on a background worker,
//! parses them through Vane's from-scratch `vHTML5` / `vCSS` / `vLayout` engine
//! (`vengine_core`), and produces structured `VaneNativeDocument` blocks that
//! `vElements` renders directly onto Vane's GPU canvas with **zero WebView2
//! host process**.

use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Instant;

use url::Url;

use crate::vengine_core::{compute_layout, parse_css, parse_html, resolve_styles, VHtmlDocument, VNodeKind};

const MAX_NATIVE_BYTES: usize = 2 * 1024 * 1024;
const MAX_NATIVE_BLOCKS: usize = 400;

/// Heavy DRM / SPA hosts kept on the compatibility host in `NativeFirst` mode.
const HEAVY_WEBAPP_HOSTS: &[&str] = &[
    "youtube.com",
    "youtu.be",
    "netflix.com",
    "spotify.com",
    "twitch.tv",
    "figma.com",
    "discord.com",
    "docs.google.com",
    "mail.google.com",
    "gemini.google.com",
    "chromewebstore.google.com",
    "open.spotify.com",
];

pub fn is_heavy_webapp_host(raw_url: &str) -> bool {
    let Ok(parsed) = Url::parse(raw_url.trim()) else {
        return false;
    };
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let bare = host.trim().to_ascii_lowercase();
    let bare = bare.strip_prefix("www.").unwrap_or(&bare);
    HEAVY_WEBAPP_HOSTS
        .iter()
        .any(|h| bare == *h || bare.ends_with(&format!(".{h}")))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaneNativeBlock {
    Heading { level: u8, text: String },
    Paragraph(String),
    Link { text: String, href: String },
    ListItem(String),
    Code(String),
    Quote(String),
    Divider,
}

#[derive(Debug, Clone)]
pub struct VaneNativeDocument {
    pub requested_url: String,
    pub final_url: String,
    pub status_code: u16,
    pub title: String,
    pub blocks: Vec<VaneNativeBlock>,
    pub dom_nodes: usize,
    pub css_rules: usize,
    pub layout_boxes: usize,
    pub fetch_ms: u64,
    pub parse_us: u64,
    pub layout_us: u64,
    pub error: Option<String>,
}

impl VaneNativeDocument {
    pub fn from_error(url: &str, message: impl Into<String>, fetch_ms: u64) -> Self {
        Self {
            requested_url: url.to_string(),
            final_url: url.to_string(),
            status_code: 0,
            title: fallback_title(url),
            blocks: Vec::new(),
            dom_nodes: 0,
            css_rules: 0,
            layout_boxes: 0,
            fetch_ms,
            parse_us: 0,
            layout_us: 0,
            error: Some(message.into()),
        }
    }
}

fn fallback_title(url: &str) -> String {
    Url::parse(url.trim())
        .ok()
        .and_then(|u| u.host_str().map(|h| h.strip_prefix("www.").unwrap_or(h).to_string()))
        .filter(|h| !h.is_empty())
        .unwrap_or_else(|| "vRenderM Native".to_string())
}

fn collapse_ws(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn resolve_href(base: &Url, href: &str) -> Option<String> {
    let trimmed = href.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('#')
        || trimmed.to_ascii_lowercase().starts_with("javascript:")
        || trimmed.to_ascii_lowercase().starts_with("data:")
    {
        return None;
    }
    let resolved = base.join(trimmed).ok()?;
    match resolved.scheme() {
        "http" | "https" => Some(resolved.into()),
        _ => None,
    }
}

fn collect_text(doc: &VHtmlDocument, node_id: usize, out: &mut String, skip_raw: bool) {
    let node = &doc.nodes[node_id];
    match &node.kind {
        VNodeKind::Text(t) => {
            if !out.is_empty() && !t.starts_with(' ') && !out.ends_with(' ') {
                out.push(' ');
            }
            out.push_str(t);
        }
        VNodeKind::Element { tag, .. } => {
            if skip_raw && matches!(tag.as_str(), "script" | "style" | "noscript" | "svg") {
                return;
            }
            if tag == "br" {
                out.push('\n');
                return;
            }
            for &child in &node.children {
                collect_text(doc, child, out, skip_raw);
            }
        }
        VNodeKind::Document => {
            for &child in &node.children {
                collect_text(doc, child, out, skip_raw);
            }
        }
    }
}

fn extract_raw_style_css(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::new();
    let mut cursor = 0usize;
    while let Some(rel_open) = lower[cursor..].find("<style") {
        let open_pos = cursor + rel_open;
        let Some(rel_gt) = lower[open_pos..].find('>') else {
            break;
        };
        let body_start = open_pos + rel_gt + 1;
        let Some(rel_close) = lower[body_start..].find("</style") else {
            break;
        };
        let body_end = body_start + rel_close;
        out.push_str(&html[body_start..body_end]);
        out.push('\n');
        cursor = body_end + 7;
    }
    out
}

fn extract_blocks(
    doc: &VHtmlDocument,
    node_id: usize,
    base_url: Option<&Url>,
    out: &mut Vec<VaneNativeBlock>,
    title_out: &mut Option<String>,
) {
    if out.len() >= MAX_NATIVE_BLOCKS {
        return;
    }
    let node = &doc.nodes[node_id];
    match &node.kind {
        VNodeKind::Document => {
            for &child in &node.children {
                extract_blocks(doc, child, base_url, out, title_out);
            }
        }
        VNodeKind::Text(t) => {
            let clean = collapse_ws(t);
            if clean.len() >= 2 {
                out.push(VaneNativeBlock::Paragraph(clean));
            }
        }
        VNodeKind::Element { tag, .. } => match tag.as_str() {
            "script" | "style" | "noscript" | "svg" | "template" | "head" => {
                if tag == "head" {
                    for &child in &node.children {
                        if doc.nodes[child].tag() == Some("title") {
                            let mut raw = String::new();
                            collect_text(doc, child, &mut raw, false);
                            let clean = collapse_ws(&raw);
                            if !clean.is_empty() && title_out.is_none() {
                                *title_out = Some(clean);
                            }
                        }
                    }
                }
            }
            "title" => {
                let mut raw = String::new();
                collect_text(doc, node_id, &mut raw, false);
                let clean = collapse_ws(&raw);
                if !clean.is_empty() && title_out.is_none() {
                    *title_out = Some(clean);
                }
            }
            "h1" | "h2" | "h3" | "h4" => {
                let level = tag.as_bytes()[1].saturating_sub(b'0').clamp(1, 4);
                let mut raw = String::new();
                collect_text(doc, node_id, &mut raw, true);
                let clean = collapse_ws(&raw);
                if !clean.is_empty() {
                    out.push(VaneNativeBlock::Heading { level, text: clean });
                }
            }
            "p" => {
                // Keep standalone links visible if paragraph only wraps links, else render text + trailing links
                let mut raw = String::new();
                collect_text(doc, node_id, &mut raw, true);
                let clean = collapse_ws(&raw);
                let mut child_links = Vec::new();
                for &child in &node.children {
                    if doc.nodes[child].tag() == Some("a") {
                        if let Some(href_raw) = doc.nodes[child].attr("href") {
                            if let Some(href) = base_url.and_then(|b| resolve_href(b, href_raw)) {
                                let mut lt = String::new();
                                collect_text(doc, child, &mut lt, true);
                                let lclean = collapse_ws(&lt);
                                if !lclean.is_empty() {
                                    child_links.push((lclean, href));
                                }
                            }
                        }
                    }
                }
                if child_links.len() == 1 && child_links[0].0 == clean {
                    let (text, href) = child_links.remove(0);
                    out.push(VaneNativeBlock::Link { text, href });
                } else {
                    if !clean.is_empty() {
                        out.push(VaneNativeBlock::Paragraph(clean));
                    }
                    for (text, href) in child_links {
                        if out.len() >= MAX_NATIVE_BLOCKS {
                            break;
                        }
                        out.push(VaneNativeBlock::Link { text, href });
                    }
                }
            }
            "a" => {
                let mut raw = String::new();
                collect_text(doc, node_id, &mut raw, true);
                let clean = collapse_ws(&raw);
                let href = node
                    .attr("href")
                    .and_then(|h| base_url.and_then(|b| resolve_href(b, h)));
                if let Some(href) = href {
                    let label = if clean.is_empty() { href.clone() } else { clean };
                    out.push(VaneNativeBlock::Link { text: label, href });
                } else if !clean.is_empty() {
                    out.push(VaneNativeBlock::Paragraph(clean));
                }
            }
            "li" => {
                let mut raw = String::new();
                collect_text(doc, node_id, &mut raw, true);
                let clean = collapse_ws(&raw);
                if !clean.is_empty() {
                    out.push(VaneNativeBlock::ListItem(clean));
                }
            }
            "pre" | "code" => {
                let mut raw = String::new();
                collect_text(doc, node_id, &mut raw, true);
                let trimmed = raw.trim();
                if !trimmed.is_empty() {
                    out.push(VaneNativeBlock::Code(trimmed.to_string()));
                }
            }
            "blockquote" => {
                let mut raw = String::new();
                collect_text(doc, node_id, &mut raw, true);
                let clean = collapse_ws(&raw);
                if !clean.is_empty() {
                    out.push(VaneNativeBlock::Quote(clean));
                }
            }
            "hr" => {
                out.push(VaneNativeBlock::Divider);
            }
            _ => {
                for &child in &node.children {
                    extract_blocks(doc, child, base_url, out, title_out);
                }
            }
        },
    }
}

pub fn parse_native_document(
    requested_url: &str,
    final_url: &str,
    status_code: u16,
    html: &str,
    fetch_ms: u64,
) -> VaneNativeDocument {
    let t_parse = Instant::now();
    let doc = parse_html(html);
    let css = extract_raw_style_css(html);
    let rules = parse_css(&css);
    let styles = resolve_styles(&doc, &rules);
    let parse_us = t_parse.elapsed().as_micros() as u64;

    let t_layout = Instant::now();
    let boxes = compute_layout(&doc, &styles, 960.0);
    let layout_us = t_layout.elapsed().as_micros() as u64;

    let base_url = Url::parse(final_url).or_else(|_| Url::parse(requested_url)).ok();
    let mut blocks = Vec::new();
    let mut title = None;
    extract_blocks(&doc, doc.root, base_url.as_ref(), &mut blocks, &mut title);

    VaneNativeDocument {
        requested_url: requested_url.to_string(),
        final_url: final_url.to_string(),
        status_code,
        title: title.unwrap_or_else(|| fallback_title(final_url)),
        blocks,
        dom_nodes: doc.node_count(),
        css_rules: rules.len(),
        layout_boxes: boxes.len(),
        fetch_ms,
        parse_us,
        layout_us,
        error: None,
    }
}

pub struct VRenderMFetcher {
    tx: Sender<(u64, String)>,
    rx: Receiver<(u64, VaneNativeDocument)>,
}

impl Default for VRenderMFetcher {
    fn default() -> Self {
        Self::new()
    }
}

impl VRenderMFetcher {
    pub fn new() -> Self {
        let (req_tx, req_rx) = mpsc::channel::<(u64, String)>();
        let (res_tx, res_rx) = mpsc::channel::<(u64, VaneNativeDocument)>();
        thread::Builder::new()
            .name("vrenderm-fetch".to_string())
            .spawn(move || {
                while let Ok((tab_id, url)) = req_rx.recv() {
                    let started = Instant::now();
                    let doc = match fetch_url_bytes(&url) {
                        Ok((final_url, status_code, bytes)) => {
                            let fetch_ms = started.elapsed().as_millis() as u64;
                            let html = String::from_utf8_lossy(&bytes).into_owned();
                            let mut parsed =
                                parse_native_document(&url, &final_url, status_code, &html, fetch_ms);
                            if status_code >= 400 && parsed.blocks.is_empty() {
                                parsed.error = Some(format!("HTTP {status_code} returned by server"));
                            }
                            parsed
                        }
                        Err(err) => {
                            let fetch_ms = started.elapsed().as_millis() as u64;
                            VaneNativeDocument::from_error(&url, err, fetch_ms)
                        }
                    };
                    if res_tx.send((tab_id, doc)).is_err() {
                        break;
                    }
                }
            })
            .ok();
        Self {
            tx: req_tx,
            rx: res_rx,
        }
    }

    pub fn fetch(&self, tab_id: u64, url: String) {
        let _ = self.tx.send((tab_id, url));
    }

    pub fn poll(&self) -> Vec<(u64, VaneNativeDocument)> {
        let mut out = Vec::new();
        while let Ok(item) = self.rx.try_recv() {
            out.push(item);
        }
        out
    }
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

#[cfg(windows)]
fn fetch_url_bytes(raw_url: &str) -> Result<(String, u16, Vec<u8>), String> {
    use core::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY,
        WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS, WINHTTP_QUERY_FLAG_NUMBER,
        WINHTTP_QUERY_STATUS_CODE,
    };

    let parsed = Url::parse(raw_url.trim()).map_err(|e| format!("Invalid URL: {e}"))?;
    let is_https = match parsed.scheme() {
        "https" => true,
        "http" => false,
        other => return Err(format!("Unsupported scheme for vRenderM Native: {other}")),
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

    let ua = to_wide_null("VaneOS/1.6.8 vRenderM/1.0");
    let host_w = to_wide_null(host);
    let verb_w = to_wide_null("GET");
    let path_w = to_wide_null(&path_q);
    let headers_w = to_wide_null("Accept: text/html,application/xhtml+xml,text/plain;q=0.9,*/*;q=0.5\r\n");

    let mut body = Vec::new();
    let mut status_code: u16 = 0;

    unsafe {
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if session.is_null() {
            return Err("Failed to initialize vNet WinHTTP session".to_string());
        }
        let _ = WinHttpSetTimeouts(session, 5000, 6000, 6000, 12000);
        let redir_policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
        let _ = WinHttpSetOption(
            session,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &redir_policy as *const u32 as *const core::ffi::c_void,
            core::mem::size_of::<u32>() as u32,
        );

        let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Err(format!("Could not connect to {host}:{port}"));
        }

        let flags = if is_https { WINHTTP_FLAG_SECURE } else { 0 };
        let req = WinHttpOpenRequest(
            conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            flags,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("Could not open vNet request".to_string());
        }

        let ok = WinHttpSendRequest(
            req,
            headers_w.as_ptr(),
            u32::MAX,
            ptr::null(),
            0,
            0,
            0,
        ) != 0
            && WinHttpReceiveResponse(req, ptr::null_mut()) != 0;

        if !ok {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err(format!("Network request failed for {host}"));
        }

        let mut sc: u32 = 0;
        let mut sc_len: u32 = core::mem::size_of::<u32>() as u32;
        if WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            &mut sc as *mut u32 as *mut core::ffi::c_void,
            &mut sc_len,
            ptr::null_mut(),
        ) != 0
        {
            status_code = sc.min(u16::MAX as u32) as u16;
        }

        let mut avail: u32 = 0;
        loop {
            if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                break;
            }
            let to_read = avail.min(64 * 1024);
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
            if read == 0 || body.len() >= MAX_NATIVE_BYTES {
                break;
            }
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
    }

    Ok((parsed.into(), status_code, body))
}

#[cfg(not(windows))]
fn fetch_url_bytes(_raw_url: &str) -> Result<(String, u16, Vec<u8>), String> {
    Err("Native WinHTTP fetcher is only available on Windows".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_native_document_blocks_and_resolves_links() {
        let html = r#"<!doctype html>
<html>
<head>
  <title>VaneOS Spec</title>
  <style>h1 { font-size: 32px; } p { color: #222; }</style>
  <script>alert('skip')</script>
</head>
<body>
  <h1>Welcome to VaneOS</h1>
  <p>Pure Rust rendering with vRenderM.</p>
  <p><a href="/docs/intro">Read Docs</a></p>
  <ul><li>Fast startup</li><li>Zero bridge overhead</li></ul>
  <blockquote>Independent by design.</blockquote>
  <pre>cargo test --workspace</pre>
  <hr/>
</body>
</html>"#;
        let doc = parse_native_document(
            "https://example.org/home",
            "https://example.org/home",
            200,
            html,
            12,
        );
        assert_eq!(doc.title, "VaneOS Spec");
        assert!(doc.dom_nodes > 5);
        assert!(doc.css_rules >= 2);
        assert!(doc.layout_boxes > 5);
        assert!(doc.error.is_none());
        assert!(doc.blocks.contains(&VaneNativeBlock::Heading {
            level: 1,
            text: "Welcome to VaneOS".to_string(),
        }));
        assert!(doc.blocks.contains(&VaneNativeBlock::Paragraph(
            "Pure Rust rendering with vRenderM.".to_string()
        )));
        assert!(doc.blocks.contains(&VaneNativeBlock::Link {
            text: "Read Docs".to_string(),
            href: "https://example.org/docs/intro".to_string(),
        }));
        assert!(doc.blocks.contains(&VaneNativeBlock::ListItem("Fast startup".to_string())));
        assert!(doc.blocks.contains(&VaneNativeBlock::Quote("Independent by design.".to_string())));
        assert!(doc.blocks.contains(&VaneNativeBlock::Code("cargo test --workspace".to_string())));
        assert!(doc.blocks.contains(&VaneNativeBlock::Divider));
        assert!(!doc.blocks.iter().any(|b| format!("{b:?}").contains("alert(")));
    }

    #[test]
    fn identifies_heavy_webapp_hosts_accurately() {
        assert!(is_heavy_webapp_host("https://www.youtube.com/watch?v=abc"));
        assert!(is_heavy_webapp_host("https://docs.google.com/document/d/1"));
        assert!(!is_heavy_webapp_host("https://example.com/"));
        assert!(!is_heavy_webapp_host("https://www.rust-lang.org/"));
    }
}
