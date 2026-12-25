use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewsItem {
    pub title: String,
    pub url: String,
    pub source: String,
    pub category: String,
    pub published: String,
    pub image_url: String,
}

struct FeedSpec {
    host: &'static str,
    path: &'static str,
    source: &'static str,
    category: &'static str,
}

const FEEDS: &[FeedSpec] = &[
    FeedSpec {
        host: "feeds.bbci.co.uk",
        path: "/news/world/rss.xml",
        source: "BBC World",
        category: "World",
    },
    FeedSpec {
        host: "feeds.arstechnica.com",
        path: "/arstechnica/technology-lab",
        source: "Ars Technica",
        category: "Tech",
    },
    FeedSpec {
        host: "feeds.bbci.co.uk",
        path: "/news/entertainment_and_arts/rss.xml",
        source: "BBC Culture",
        category: "Entertainment",
    },
];

pub struct NewsFetcher {
    tx: Sender<()>,
    rx: Receiver<Vec<NewsItem>>,
}

impl NewsFetcher {
    pub fn new(repaint: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<()>();
        let (res_tx, res_rx) = mpsc::channel::<Vec<NewsItem>>();

        thread::spawn(move || {
            while req_rx.recv().is_ok() {
                while req_rx.try_recv().is_ok() {}
                let items = fetch_all_feeds();
                if res_tx.send(items).is_ok() {
                    (repaint)();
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

    pub fn poll(&self) -> Option<Vec<NewsItem>> {
        let mut latest = None;
        while let Ok(items) = self.rx.try_recv() {
            latest = Some(items);
        }
        latest
    }
}

fn fetch_all_feeds() -> Vec<NewsItem> {
    let mut buckets: Vec<Vec<NewsItem>> = Vec::with_capacity(FEEDS.len());
    for spec in FEEDS {
        let raw = http_get_https(spec.host, spec.path);
        let parsed = if raw.is_empty() {
            Vec::new()
        } else {
            parse_feed_xml(&raw, spec.source, spec.category, 6)
        };
        buckets.push(parsed);
    }

    // Round-robin interleave so Tech, World, and Entertainment are balanced right away.
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for round in 0..6 {
        for bucket in &buckets {
            if let Some(item) = bucket.get(round) {
                let key = item.title.to_ascii_lowercase();
                if seen.insert(key) {
                    out.push(item.clone());
                }
            }
        }
    }
    out
}

pub fn decode_xml_entities(input: &str) -> String {
    let mut s = input
        .replace("<![CDATA[", "")
        .replace("]]>", "")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&#8217;", "\u{2019}")
        .replace("&#8216;", "\u{2018}")
        .replace("&#8220;", "\u{201C}")
        .replace("&#8221;", "\u{201D}")
        .replace("&#8211;", "\u{2013}")
        .replace("&#8212;", "\u{2014}")
        .replace("&nbsp;", " ");
    // Strip any embedded HTML tags from titles/dates
    let mut cleaned = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.drain(..) {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => cleaned.push(ch),
            _ => {}
        }
    }
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn extract_tag(block: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let start = block.find(&open)?;
    let after_open = block[start + open.len()..].find('>')? + start + open.len() + 1;
    let end = block[after_open..].find(&close)? + after_open;
    Some(block[after_open..end].trim().to_string())
}

fn extract_atom_link(block: &str) -> Option<String> {
    let mut rest = block;
    while let Some(pos) = rest.find("<link") {
        rest = &rest[pos + 5..];
        let tag_end = rest.find('>')?;
        let attrs = &rest[..tag_end];
        if let Some(href_pos) = attrs.find("href=\"") {
            let after = &attrs[href_pos + 6..];
            if let Some(end_q) = after.find('"') {
                return Some(after[..end_q].to_string());
            }
        }
        rest = &rest[tag_end + 1..];
    }
    None
}

fn short_date(raw: &str) -> String {
    let clean = decode_xml_entities(raw);
    // Trim RFC-822 day/time clutter to concise readable date when possible
    let parts: Vec<&str> = clean.split_whitespace().collect();
    if parts.len() >= 4 && parts[0].ends_with(',') {
        format!("{} {}", parts[1], parts[2])
    } else if clean.len() >= 10 && clean.chars().nth(4) == Some('-') {
        clean[..10].to_string()
    } else {
        clean.chars().take(18).collect()
    }
}

fn extract_attr(attrs: &str, name: &str) -> Option<String> {
    let needle_dq = format!("{name}=\"");
    if let Some(pos) = attrs.find(&needle_dq) {
        let rest = &attrs[pos + needle_dq.len()..];
        let end = rest.find('"')?;
        return Some(rest[..end].to_string());
    }
    let needle_sq = format!("{name}='");
    if let Some(pos) = attrs.find(&needle_sq) {
        let rest = &attrs[pos + needle_sq.len()..];
        let end = rest.find('\'')?;
        return Some(rest[..end].to_string());
    }
    None
}

fn clean_http_url(raw: String) -> Option<String> {
    let cleaned = raw
        .replace("<![CDATA[", "")
        .replace("]]>", "")
        .replace("&amp;", "&")
        .trim()
        .to_string();
    if cleaned.starts_with("https://") || cleaned.starts_with("http://") {
        Some(cleaned)
    } else {
        None
    }
}

fn extract_image_url(block: &str) -> String {
    for tag in ["<media:thumbnail", "<media:content"] {
        let mut rest = block;
        while let Some(pos) = rest.find(tag) {
            rest = &rest[pos + tag.len()..];
            let Some(end) = rest.find('>') else { break };
            let attrs = &rest[..end];
            if let Some(u) = extract_attr(attrs, "url").and_then(clean_http_url) {
                return u;
            }
            rest = &rest[end + 1..];
        }
    }
    let mut rest = block;
    while let Some(pos) = rest.find("<enclosure") {
        rest = &rest[pos + 10..];
        let Some(end) = rest.find('>') else { break };
        let attrs = &rest[..end];
        let is_img = extract_attr(attrs, "type")
            .map(|t| t.to_ascii_lowercase().starts_with("image/"))
            .unwrap_or(false);
        if is_img {
            if let Some(u) = extract_attr(attrs, "url").and_then(clean_http_url) {
                return u;
            }
        }
        rest = &rest[end + 1..];
    }
    // Check <img src="..."> inside description or content:encoded
    for tag in ["description", "content:encoded"] {
        if let Some(raw_html) = extract_tag(block, tag) {
            let unesc = raw_html.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"");
            if let Some(pos) = unesc.find("<img") {
                let tail = &unesc[pos + 4..];
                if let Some(end) = tail.find('>') {
                    if let Some(u) = extract_attr(&tail[..end], "src").and_then(clean_http_url) {
                        return u;
                    }
                }
            }
        }
    }
    String::new()
}

pub fn parse_feed_xml(xml: &str, source: &str, category: &str, limit: usize) -> Vec<NewsItem> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    let is_atom = xml.contains("<entry") && !xml.contains("<item");
    let open_tok = if is_atom { "<entry" } else { "<item" };
    let close_tok = if is_atom { "</entry>" } else { "</item>" };

    while out.len() < limit {
        let Some(rel_start) = xml[pos..].find(open_tok) else {
            break;
        };
        let start = pos + rel_start;
        let Some(rel_end) = xml[start..].find(close_tok) else {
            break;
        };
        let block = &xml[start..start + rel_end];
        pos = start + rel_end + close_tok.len();

        let title = extract_tag(block, "title")
            .map(|t| decode_xml_entities(&t))
            .unwrap_or_default();
        let url_raw = if is_atom {
            extract_atom_link(block).or_else(|| extract_tag(block, "id"))
        } else {
            extract_tag(block, "link")
        };
        let url = url_raw
            .map(|u| decode_xml_entities(&u))
            .unwrap_or_default();
        if title.is_empty() || !(url.starts_with("https://") || url.starts_with("http://")) {
            continue;
        }
        let published = extract_tag(block, "pubDate")
            .or_else(|| extract_tag(block, "published"))
            .or_else(|| extract_tag(block, "updated"))
            .map(|d| short_date(&d))
            .unwrap_or_default();

        let image_url = extract_image_url(block);

        out.push(NewsItem {
            title,
            url,
            source: source.to_string(),
            category: category.to_string(),
            published,
            image_url,
        });
    }
    out
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

#[cfg(windows)]
fn http_get_https(host: &str, path: &str) -> String {
    use core::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_FLAG_SECURE,
    };

    let ua = to_wide_null("VaneBrowser/1.0");
    let host_w = to_wide_null(host);
    let verb_w = to_wide_null("GET");
    let path_w = to_wide_null(path);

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
        let _ = WinHttpSetTimeouts(session, 3500, 3500, 3500, 4000);

        let conn = WinHttpConnect(session, host_w.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return String::new();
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
            return String::new();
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

    String::from_utf8_lossy(&body).into_owned()
}

#[cfg(not(windows))]
fn http_get_https(_host: &str, _path: &str) -> String {
    String::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rss_items_with_cdata_and_entities() {
        let xml = r#"<rss><channel>
          <item>
            <title><![CDATA[Rust &amp; Chromium: Fast &quot;Safe&quot; Browsers]]></title>
            <link>https://example.com/story-1</link>
            <media:thumbnail url="https://cdn.example.com/img1.jpg?w=600&amp;q=80"/>
            <pubDate>Fri, 25 Dec 2026 10:00:00 GMT</pubDate>
          </item>
          <item>
            <title>Unsafe Scheme Ignored</title>
            <link>javascript:alert(1)</link>
          </item>
        </channel></rss>"#;
        let items = parse_feed_xml(xml, "Ars Technica", "Tech", 5);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Rust & Chromium: Fast \"Safe\" Browsers");
        assert_eq!(items[0].published, "25 Dec");
        assert_eq!(items[0].category, "Tech");
        assert_eq!(items[0].image_url, "https://cdn.example.com/img1.jpg?w=600&q=80");
    }

    #[test]
    fn parses_atom_entries_with_href_links() {
        let xml = r#"<feed>
          <entry>
            <title>Atom Headline</title>
            <link rel="alternate" href="https://example.com/atom-1"/>
            <enclosure type="image/jpeg" url="https://cdn.example.com/encl.jpg"/>
            <updated>2026-12-25T10:00:00Z</updated>
          </entry>
        </feed>"#;
        let items = parse_feed_xml(xml, "BBC World", "World", 5);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].url, "https://example.com/atom-1");
        assert_eq!(items[0].published, "2026-12-25");
        assert_eq!(items[0].image_url, "https://cdn.example.com/encl.jpg");
    }
}
