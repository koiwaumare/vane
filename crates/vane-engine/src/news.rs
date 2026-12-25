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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WallpaperPhoto {
    pub id: String,
    pub title: String,
    pub copyright: String,
    pub url: String,
}

pub const NEWS_REGIONS: &[(&str, &str)] = &[
    ("global", "Global"),
    ("id", "Indonesia"),
    ("us", "United States"),
    ("gb", "United Kingdom"),
    ("sg", "Singapore"),
    ("jp", "Japan"),
    ("de", "Germany"),
    ("in", "India"),
];

pub const NEWS_CATEGORIES: &[(&str, &str)] = &[
    ("all", "Top Stories"),
    ("world", "World"),
    ("tech", "Technology"),
    ("business", "Business"),
    ("sports", "Sports"),
    ("entertainment", "Entertainment"),
    ("science", "Science"),
];

#[derive(Debug, Clone)]
struct FeedSpec {
    host: String,
    path: String,
    source: String,
    category: String,
}

fn build_feeds_for(region: &str, category: &str) -> Vec<FeedSpec> {
    let reg = region.trim().to_ascii_lowercase();
    let cat = category.trim().to_ascii_lowercase();

    let (hl, gl, ceid) = match reg.as_str() {
        "id" => ("id", "ID", "ID:id"),
        "us" => ("en-US", "US", "US:en"),
        "gb" => ("en-GB", "GB", "GB:en"),
        "sg" => ("en-SG", "SG", "SG:en"),
        "jp" => ("ja", "JP", "JP:ja"),
        "de" => ("de", "DE", "DE:de"),
        "in" => ("en-IN", "IN", "IN:en"),
        _ => ("en-US", "US", "US:en"),
    };

    let mut feeds = Vec::new();
    let wants = |c: &str| cat == "all" || cat.is_empty() || cat == c;

    // Rich photo-enabled RSS sources first so featured carousel & cards show crisp photos
    if reg == "id" {
        if wants("world") || wants("all") {
            feeds.push(FeedSpec {
                host: "www.bbc.com".to_string(),
                path: "/indonesia/index.xml".to_string(),
                source: "BBC Indonesia".to_string(),
                category: "World".to_string(),
            });
            feeds.push(FeedSpec {
                host: "www.antaranews.com".to_string(),
                path: "/rss/terkini.xml".to_string(),
                source: "ANTARA News".to_string(),
                category: "World".to_string(),
            });
        }
        if wants("tech") {
            feeds.push(FeedSpec {
                host: "www.antaranews.com".to_string(),
                path: "/rss/tekno.xml".to_string(),
                source: "ANTARA Tekno".to_string(),
                category: "Tech".to_string(),
            });
        }
        if wants("business") {
            feeds.push(FeedSpec {
                host: "www.antaranews.com".to_string(),
                path: "/rss/ekonomi.xml".to_string(),
                source: "ANTARA Ekonomi".to_string(),
                category: "Business".to_string(),
            });
        }
        if wants("sports") {
            feeds.push(FeedSpec {
                host: "www.antaranews.com".to_string(),
                path: "/rss/olahraga.xml".to_string(),
                source: "ANTARA Sports".to_string(),
                category: "Sports".to_string(),
            });
        }
        if wants("entertainment") {
            feeds.push(FeedSpec {
                host: "www.antaranews.com".to_string(),
                path: "/rss/hiburan.xml".to_string(),
                source: "ANTARA Culture".to_string(),
                category: "Entertainment".to_string(),
            });
        }
    } else if reg == "sg" {
        if wants("world") || wants("all") {
            feeds.push(FeedSpec {
                host: "www.channelnewsasia.com".to_string(),
                path: "/api/v1/rss-outbound-feed?_format=xml".to_string(),
                source: "CNA".to_string(),
                category: "World".to_string(),
            });
        }
        if wants("business") {
            feeds.push(FeedSpec {
                host: "www.channelnewsasia.com".to_string(),
                path: "/api/v1/rss-outbound-feed?_format=xml&category=6936".to_string(),
                source: "CNA Business".to_string(),
                category: "Business".to_string(),
            });
        }
    }

    // Core high-resolution editorial feeds (BBC + Ars Technica + The Verge/Science)
    if wants("world") && reg != "id" {
        feeds.push(FeedSpec {
            host: "feeds.bbci.co.uk".to_string(),
            path: if reg == "gb" {
                "/news/uk/rss.xml".to_string()
            } else {
                "/news/world/rss.xml".to_string()
            },
            source: if reg == "gb" { "BBC UK" } else { "BBC World" }.to_string(),
            category: "World".to_string(),
        });
    }
    if wants("tech") {
        feeds.push(FeedSpec {
            host: "feeds.arstechnica.com".to_string(),
            path: "/arstechnica/technology-lab".to_string(),
            source: "Ars Technica".to_string(),
            category: "Tech".to_string(),
        });
    }
    if wants("business") && reg != "id" {
        feeds.push(FeedSpec {
            host: "feeds.bbci.co.uk".to_string(),
            path: "/news/business/rss.xml".to_string(),
            source: "BBC Business".to_string(),
            category: "Business".to_string(),
        });
    }
    if wants("sports") && reg != "id" {
        feeds.push(FeedSpec {
            host: "feeds.bbci.co.uk".to_string(),
            path: "/sport/rss.xml".to_string(),
            source: "BBC Sport".to_string(),
            category: "Sports".to_string(),
        });
    }
    if wants("entertainment") && reg != "id" {
        feeds.push(FeedSpec {
            host: "feeds.bbci.co.uk".to_string(),
            path: "/news/entertainment_and_arts/rss.xml".to_string(),
            source: "BBC Culture".to_string(),
            category: "Entertainment".to_string(),
        });
    }
    if wants("science") {
        feeds.push(FeedSpec {
            host: "feeds.bbci.co.uk".to_string(),
            path: "/news/science_and_environment/rss.xml".to_string(),
            source: "BBC Science".to_string(),
            category: "Science".to_string(),
        });
    }

    // Add Google News localized topic feed for targeted regional coverage
    let gn_topic = match cat.as_str() {
        "world" => Some(("WORLD", "World")),
        "tech" => Some(("TECHNOLOGY", "Tech")),
        "business" => Some(("BUSINESS", "Business")),
        "sports" => Some(("SPORTS", "Sports")),
        "entertainment" => Some(("ENTERTAINMENT", "Entertainment")),
        "science" => Some(("SCIENCE", "Science")),
        _ => None,
    };
    if matches!(reg.as_str(), "us" | "jp" | "de" | "in" | "sg" | "id" | "gb") {
        let path = match gn_topic {
            Some((topic, _)) => format!(
                "/rss/headlines/section/topic/{topic}?hl={hl}&gl={gl}&ceid={ceid}"
            ),
            None => format!("/rss?hl={hl}&gl={gl}&ceid={ceid}"),
        };
        let label = gn_topic.map(|(_, l)| l).unwrap_or("World");
        feeds.push(FeedSpec {
            host: "news.google.com".to_string(),
            path,
            source: "Local News".to_string(),
            category: label.to_string(),
        });
    }

    feeds
}

struct FetchReq {
    region: String,
    category: String,
}

pub struct NewsFetcher {
    tx: Sender<FetchReq>,
    rx: Receiver<Vec<NewsItem>>,
    wp_tx: Sender<()>,
    wp_rx: Receiver<Vec<WallpaperPhoto>>,
}

impl NewsFetcher {
    pub fn new(repaint: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<FetchReq>();
        let (res_tx, res_rx) = mpsc::channel::<Vec<NewsItem>>();
        let rp_news = repaint.clone();

        thread::spawn(move || {
            while let Ok(mut req) = req_rx.recv() {
                while let Ok(newer) = req_rx.try_recv() {
                    req = newer;
                }
                let items = fetch_feeds(&req.region, &req.category);
                if res_tx.send(items).is_ok() {
                    (rp_news)();
                }
            }
        });

        let (wp_tx, wp_req_rx) = mpsc::channel::<()>();
        let (wp_res_tx, wp_rx) = mpsc::channel::<Vec<WallpaperPhoto>>();
        thread::spawn(move || {
            while wp_req_rx.recv().is_ok() {
                while wp_req_rx.try_recv().is_ok() {}
                let photos = fetch_bing_wallpapers();
                if !photos.is_empty() && wp_res_tx.send(photos).is_ok() {
                    (repaint)();
                }
            }
        });

        Self {
            tx: req_tx,
            rx: res_rx,
            wp_tx,
            wp_rx,
        }
    }

    pub fn request_refresh(&self) {
        self.request_refresh_for("global", "all");
    }

    pub fn request_refresh_for(&self, region: &str, category: &str) {
        let _ = self.tx.send(FetchReq {
            region: region.to_string(),
            category: category.to_string(),
        });
    }

    pub fn request_wallpapers(&self) {
        let _ = self.wp_tx.send(());
    }

    pub fn poll(&self) -> Option<Vec<NewsItem>> {
        let mut latest = None;
        while let Ok(items) = self.rx.try_recv() {
            latest = Some(items);
        }
        latest
    }

    pub fn poll_wallpapers(&self) -> Option<Vec<WallpaperPhoto>> {
        let mut latest = None;
        while let Ok(items) = self.wp_rx.try_recv() {
            latest = Some(items);
        }
        latest
    }
}

fn fetch_feeds(region: &str, category: &str) -> Vec<NewsItem> {
    let specs = build_feeds_for(region, category);
    let buckets: Vec<Vec<NewsItem>> = thread::scope(|s| {
        let handles: Vec<_> = specs
            .iter()
            .map(|spec| {
                s.spawn(move || {
                    let raw = http_get_https(&spec.host, &spec.path);
                    if raw.is_empty() {
                        Vec::new()
                    } else {
                        parse_feed_xml(&raw, &spec.source, &spec.category, 14)
                    }
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_default())
            .collect()
    });

    // Prioritize image-bearing stories first inside round-robin so carousel hero looks rich
    let mut with_img = Vec::new();
    let mut without_img = Vec::new();
    let mut seen = HashSet::new();
    for round in 0..14 {
        for bucket in &buckets {
            if let Some(item) = bucket.get(round) {
                let key = item.title.to_ascii_lowercase();
                if seen.insert(key) {
                    if !item.image_url.is_empty() {
                        with_img.push(item.clone());
                    } else {
                        without_img.push(item.clone());
                    }
                }
            }
        }
    }
    with_img.extend(without_img);
    with_img.truncate(48);
    with_img
}

/// Fetches up to 12 real high-resolution scenic photography wallpapers from Bing's daily archive.
pub fn fetch_bing_wallpapers() -> Vec<WallpaperPhoto> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for path in [
        "/HPImageArchive.aspx?format=js&idx=0&n=8&mkt=en-US",
        "/HPImageArchive.aspx?format=js&idx=7&n=6&mkt=en-US",
    ] {
        let raw = http_get_https("www.bing.com", path);
        for photo in parse_bing_wallpapers_json(&raw) {
            if seen.insert(photo.url.clone()) {
                out.push(photo);
            }
        }
    }
    out.truncate(12);
    out
}

pub fn parse_bing_wallpapers_json(raw: &str) -> Vec<WallpaperPhoto> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let Some(arr) = val.get("images").and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (i, item) in arr.iter().enumerate() {
        let urlbase = item
            .get("urlbase")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let url_rel = item
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let full_url = if !urlbase.is_empty() {
            format!("https://www.bing.com{urlbase}_1920x1080.jpg")
        } else if !url_rel.is_empty() {
            format!("https://www.bing.com{url_rel}")
        } else {
            continue;
        };
        let title = item
            .get("title")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("Scenic {}", i + 1));
        let copyright = item
            .get("copyright")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let id = item
            .get("startdate")
            .and_then(|v| v.as_str())
            .unwrap_or("photo")
            .to_string();
        out.push(WallpaperPhoto {
            id: format!("bing-{id}-{i}"),
            title,
            copyright,
            url: full_url,
        });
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
    for tag in ["description", "content:encoded"] {
        if let Some(raw_html) = extract_tag(block, tag) {
            let unesc = raw_html
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"");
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

        let raw_title = extract_tag(block, "title")
            .map(|t| decode_xml_entities(&t))
            .unwrap_or_default();
        // Split trailing " - Source" from Google News titles into clean source chip
        let (title, item_source) = if source == "Local News" {
            if let Some((t, s)) = raw_title.rsplit_once(" - ") {
                (t.trim().to_string(), s.trim().to_string())
            } else {
                (raw_title, source.to_string())
            }
        } else {
            let extracted_src = extract_tag(block, "source")
                .map(|s| decode_xml_entities(&s))
                .filter(|s| !s.is_empty());
            (raw_title, extracted_src.unwrap_or_else(|| source.to_string()))
        };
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
            source: item_source,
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

    let ua = to_wide_null("VaneBrowser/1.2");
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
        let _ = WinHttpSetTimeouts(session, 3500, 3500, 3500, 4500);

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
        assert_eq!(
            items[0].image_url,
            "https://cdn.example.com/img1.jpg?w=600&q=80"
        );
    }

    #[test]
    fn parses_bing_wallpapers_payload() {
        let json = r#"{"images":[{"startdate":"20261225","title":"Alpine Lake","copyright":"Demo","urlbase":"/th?id=OHR.Alpine"}]}"#;
        let photos = parse_bing_wallpapers_json(json);
        assert_eq!(photos.len(), 1);
        assert_eq!(photos[0].title, "Alpine Lake");
        assert_eq!(
            photos[0].url,
            "https://www.bing.com/th?id=OHR.Alpine_1920x1080.jpg"
        );
    }
}
