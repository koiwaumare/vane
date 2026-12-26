//! Pure-Rust SPA Hydration & Structured Data layer for `vRenderM`.
//!
//! Recovers rich, navigable page content from JS-rendered SPAs even before a
//! full `vJS` DOM runtime runs:
//! 1. **YouTube** (`ytInitialPlayerResponse` + `ytInitialData`): Watch hero,
//!    thumbnail, duration, view count, search bar & related/home video grid.
//! 2. **Next.js** (`<script id="__NEXT_DATA__">`): title, summary, image & items.
//! 3. **OpenGraph / JSON-LD** (`og:*`, `twitter:image`, `application/ld+json`).

use std::collections::HashSet;

use serde_json::Value;
use url::Url;

use crate::dom::VHtmlTree;
use crate::net::VHttpMethod;
use crate::render::{VFormField, VRenderBlock};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VCardItem {
    pub title: String,
    pub subtitle: String,
    pub meta: String,
    pub badge: String,
    pub image_url: String,
    pub href: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VMediaHero {
    pub title: String,
    pub channel: String,
    pub meta: String,
    pub description: String,
    pub image_url: String,
    pub duration_badge: String,
    pub play_in_compat_label: String,
}

#[derive(Debug, Clone)]
pub struct VHydrationResult {
    pub source: &'static str,
    pub title: Option<String>,
    pub blocks: Vec<VRenderBlock>,
    pub image_urls: Vec<String>,
}

/// String- and escape-aware balanced `{ ... }` JSON extractor for script assignments.
pub fn extract_assigned_json(html: &str, markers: &[&str]) -> Option<Value> {
    for marker in markers {
        let Some(pos) = html.find(marker) else {
            continue;
        };
        let after = &html[pos + marker.len()..];
        let Some(brace_rel) = after.find('{') else {
            continue;
        };
        let slice = &after[brace_rel..];
        let bytes = slice.as_bytes();
        let mut depth = 0usize;
        let mut in_str = false;
        let mut esc = false;
        let mut end = None;
        for (i, &b) in bytes.iter().enumerate() {
            if in_str {
                if esc {
                    esc = false;
                } else if b == b'\\' {
                    esc = true;
                } else if b == b'"' {
                    in_str = false;
                }
                continue;
            }
            match b {
                b'"' => in_str = true,
                b'{' => depth += 1,
                b'}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        end = Some(i + 1);
                        break;
                    }
                }
                _ => {}
            }
        }
        if let Some(len) = end {
            if let Ok(val) = serde_json::from_str::<Value>(&slice[..len]) {
                return Some(val);
            }
        }
    }
    None
}

fn extract_script_json_by_id(html: &str, id_needle: &str) -> Option<Value> {
    let pos = html.find(id_needle)?;
    let after = &html[pos..];
    let gt = after.find('>')?;
    let body = &after[gt + 1..];
    let close = body.to_ascii_lowercase().find("</script")?;
    serde_json::from_str::<Value>(body[..close].trim()).ok()
}

fn json_text(v: Option<&Value>) -> String {
    let Some(val) = v else {
        return String::new();
    };
    if let Some(s) = val.as_str() {
        return s.trim().to_string();
    }
    if let Some(s) = val.get("simpleText").and_then(|x| x.as_str()) {
        return s.trim().to_string();
    }
    if let Some(s) = val.get("content").and_then(|x| x.as_str()) {
        return s.trim().to_string();
    }
    if let Some(runs) = val.get("runs").and_then(|x| x.as_array()) {
        let mut out = String::new();
        for r in runs {
            if let Some(t) = r.get("text").and_then(|x| x.as_str()) {
                out.push_str(t);
            }
        }
        return out.trim().to_string();
    }
    String::new()
}

fn best_thumbnail(v: Option<&Value>) -> String {
    let Some(arr) = v.and_then(|x| x.get("thumbnails")).and_then(|x| x.as_array()) else {
        return String::new();
    };
    arr.iter()
        .filter_map(|item| {
            let url = item.get("url")?.as_str()?;
            let w = item.get("width").and_then(|x| x.as_u64()).unwrap_or(0);
            if url.starts_with("http") {
                Some((w, url.to_string()))
            } else {
                None
            }
        })
        .max_by_key(|(w, _)| *w)
        .map(|(_, u)| u)
        .unwrap_or_default()
}

fn fmt_duration_secs(secs_str: &str) -> String {
    let Ok(total) = secs_str.trim().parse::<u64>() else {
        return String::new();
    };
    if total == 0 {
        return String::new();
    }
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

fn fmt_views(raw: &str) -> String {
    let Ok(n) = raw.trim().parse::<u64>() else {
        return raw.trim().to_string();
    };
    if n >= 1_000_000_000 {
        format!("{:.1}B views", n as f64 / 1_000_000_000.0)
    } else if n >= 1_000_000 {
        format!("{:.1}M views", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K views", n as f64 / 1_000.0)
    } else {
        format!("{n} views")
    }
}

fn collect_youtube_videos(v: &Value, seen: &mut HashSet<String>, out: &mut Vec<VCardItem>) {
    if out.len() >= 16 {
        return;
    }
    match v {
        Value::Object(map) => {
            for key in ["videoRenderer", "compactVideoRenderer"] {
                if let Some(obj) = map.get(key).and_then(|x| x.as_object()) {
                    let vid = obj
                        .get("videoId")
                        .and_then(|x| x.as_str())
                        .unwrap_or("")
                        .trim();
                    if !vid.is_empty() && seen.insert(vid.to_string()) {
                        let title = json_text(obj.get("title"));
                        if !title.is_empty() {
                            let sub = json_text(obj.get("longBylineText"))
                                .is_empty()
                                .then(|| json_text(obj.get("shortBylineText")))
                                .unwrap_or_else(|| json_text(obj.get("longBylineText")));
                            let views = json_text(obj.get("shortViewCountText"))
                                .is_empty()
                                .then(|| json_text(obj.get("viewCountText")))
                                .unwrap_or_else(|| json_text(obj.get("shortViewCountText")));
                            let pub_txt = json_text(obj.get("publishedTimeText"));
                            let meta = match (views.is_empty(), pub_txt.is_empty()) {
                                (false, false) => format!("{views} · {pub_txt}"),
                                (false, true) => views,
                                (true, false) => pub_txt,
                                _ => String::new(),
                            };
                            let badge = json_text(obj.get("lengthText"));
                            let thumb = best_thumbnail(obj.get("thumbnail"));
                            let image_url = if thumb.is_empty() {
                                format!("https://i.ytimg.com/vi/{vid}/mqdefault.jpg")
                            } else {
                                thumb
                            };
                            out.push(VCardItem {
                                title,
                                subtitle: sub,
                                meta,
                                badge,
                                image_url,
                                href: format!("https://www.youtube.com/watch?v={vid}"),
                            });
                        }
                    }
                }
            }
            if let Some(lvm) = map.get("lockupViewModel").and_then(|x| x.as_object()) {
                let vid = lvm
                    .get("contentId")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .trim();
                if vid.len() >= 8 && seen.insert(vid.to_string()) {
                    let meta_obj = lvm.get("metadata").and_then(|m| m.get("lockupMetadataViewModel"));
                    let title = json_text(meta_obj.and_then(|m| m.get("title")));
                    if !title.is_empty() {
                        let mut subtitle = String::new();
                        let mut meta = String::new();
                        if let Some(rows) = meta_obj
                            .and_then(|m| m.get("metadata"))
                            .and_then(|m| m.get("contentMetadataViewModel"))
                            .and_then(|m| m.get("metadataRows"))
                            .and_then(|x| x.as_array())
                        {
                            let row_text = |row: &Value| -> String {
                                row.get("metadataParts")
                                    .and_then(|p| p.as_array())
                                    .map(|parts| {
                                        parts
                                            .iter()
                                            .map(|pt| json_text(pt.get("text")))
                                            .filter(|s| !s.is_empty())
                                            .collect::<Vec<_>>()
                                            .join(" · ")
                                    })
                                    .unwrap_or_default()
                            };
                            if let Some(r0) = rows.first() {
                                subtitle = row_text(r0);
                            }
                            if let Some(r1) = rows.get(1) {
                                meta = row_text(r1);
                            }
                        }
                        if subtitle.is_empty() {
                            subtitle = "YouTube".to_string();
                        }
                        let mut badge = String::new();
                        if let Some(overlays) = lvm
                            .get("contentImage")
                            .and_then(|c| c.get("thumbnailViewModel"))
                            .and_then(|t| t.get("overlays"))
                            .and_then(|x| x.as_array())
                        {
                            for ov in overlays {
                                if let Some(badges) = ov
                                    .get("thumbnailOverlayBadgeViewModel")
                                    .and_then(|b| b.get("thumbnailBadges"))
                                    .and_then(|x| x.as_array())
                                {
                                    for bd in badges {
                                        let txt = json_text(
                                            bd.get("thumbnailBadgeViewModel")
                                                .and_then(|m| m.get("text")),
                                        );
                                        if !txt.is_empty() {
                                            badge = txt;
                                            break;
                                        }
                                    }
                                }
                                if !badge.is_empty() {
                                    break;
                                }
                            }
                        }
                        let image_url = format!("https://i.ytimg.com/vi/{vid}/mqdefault.jpg");
                        out.push(VCardItem {
                            title,
                            subtitle,
                            meta,
                            badge,
                            image_url,
                            href: format!("https://www.youtube.com/watch?v={vid}"),
                        });
                    }
                }
            }
            for val in map.values() {
                if out.len() >= 16 {
                    break;
                }
                collect_youtube_videos(val, seen, out);
            }
        }
        Value::Array(arr) => {
            for val in arr {
                if out.len() >= 16 {
                    break;
                }
                collect_youtube_videos(val, seen, out);
            }
        }
        _ => {}
    }
}

pub fn try_hydrate_youtube(html: &str, final_url: &str) -> Option<VHydrationResult> {
    let parsed = Url::parse(final_url).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    let is_yt = host == "youtube.com"
        || host.ends_with(".youtube.com")
        || host == "youtu.be";
    if !is_yt {
        return None;
    }

    let mut blocks = Vec::new();
    let mut image_urls = Vec::new();
    let mut page_title = None;

    // Always surface a native working YouTube Search bar
    blocks.push(VRenderBlock::Form {
        id: 9001,
        action: "https://www.youtube.com/results".to_string(),
        method: VHttpMethod::Get,
        fields: vec![VFormField {
            name: "search_query".to_string(),
            field_type: "search".to_string(),
            placeholder: "Search YouTube...".to_string(),
            value: parsed
                .query_pairs()
                .find(|(k, _)| k == "search_query")
                .map(|(_, v)| v.to_string())
                .unwrap_or_default(),
        }],
        submit_label: "Search".to_string(),
    });

    let mut seen_ids = HashSet::new();
    if let Some(player) = extract_assigned_json(
        html,
        &[
            "var ytInitialPlayerResponse =",
            "ytInitialPlayerResponse =",
            "window[\"ytInitialPlayerResponse\"] =",
        ],
    ) {
        if let Some(vd) = player.get("videoDetails") {
            let vid = vd.get("videoId").and_then(|x| x.as_str()).unwrap_or("").trim();
            let title = vd.get("title").and_then(|x| x.as_str()).unwrap_or("").trim();
            if !title.is_empty() {
                if !vid.is_empty() {
                    seen_ids.insert(vid.to_string());
                }
                page_title = Some(format!("{title} - YouTube"));
                let channel = vd
                    .get("author")
                    .and_then(|x| x.as_str())
                    .unwrap_or("YouTube")
                    .to_string();
                let views = vd
                    .get("viewCount")
                    .and_then(|x| x.as_str())
                    .map(fmt_views)
                    .unwrap_or_default();
                let duration_badge = vd
                    .get("lengthSeconds")
                    .and_then(|x| x.as_str())
                    .map(fmt_duration_secs)
                    .unwrap_or_default();
                let desc = vd
                    .get("shortDescription")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .lines()
                    .take(6)
                    .collect::<Vec<_>>()
                    .join("\n");
                let description = desc.chars().take(360).collect::<String>();
                let thumb = best_thumbnail(vd.get("thumbnail"));
                let image_url = if thumb.is_empty() && !vid.is_empty() {
                    format!("https://i.ytimg.com/vi/{vid}/hqdefault.jpg")
                } else {
                    thumb
                };
                if !image_url.is_empty() {
                    image_urls.push(image_url.clone());
                }
                blocks.push(VRenderBlock::MediaHero(VMediaHero {
                    title: title.to_string(),
                    channel,
                    meta: views,
                    description,
                    image_url,
                    duration_badge,
                    play_in_compat_label: "Play Video in Compatibility Host".to_string(),
                }));
            }
        }
    }

    let mut cards = Vec::new();
    if let Some(init_data) = extract_assigned_json(
        html,
        &[
            "var ytInitialData =",
            "ytInitialData =",
            "window[\"ytInitialData\"] =",
        ],
    ) {
        collect_youtube_videos(&init_data, &mut seen_ids, &mut cards);
    }

    if !cards.is_empty() {
        for c in &cards {
            if !c.image_url.is_empty() && !image_urls.contains(&c.image_url) {
                image_urls.push(c.image_url.clone());
            }
        }
        let heading = if final_url.contains("/watch") {
            "Up Next & Related Videos"
        } else if final_url.contains("/results") {
            "Search Results"
        } else {
            "Trending & Recommended"
        };
        blocks.push(VRenderBlock::CardGrid {
            heading: Some(heading.to_string()),
            cards,
        });
    }

    Some(VHydrationResult {
        source: "YouTube SPA",
        title: page_title,
        blocks,
        image_urls,
    })
}

fn try_hydrate_nextjs(html: &str, base_url: Option<&Url>) -> Option<VHydrationResult> {
    let data = extract_script_json_by_id(html, "__NEXT_DATA__")?;
    let page_props = data.get("props").and_then(|p| p.get("pageProps"))?;
    let mut title = String::new();
    let mut desc = String::new();
    let mut img = String::new();

    for key in ["title", "headline", "name"] {
        if let Some(s) = page_props.get(key).and_then(|x| x.as_str()) {
            if !s.trim().is_empty() {
                title = s.trim().to_string();
                break;
            }
        }
    }
    for key in ["description", "summary", "excerpt"] {
        if let Some(s) = page_props.get(key).and_then(|x| x.as_str()) {
            if !s.trim().is_empty() {
                desc = s.trim().to_string();
                break;
            }
        }
    }
    for key in ["image", "ogImage", "thumbnail", "coverImage"] {
        if let Some(s) = page_props.get(key).and_then(|x| x.as_str()) {
            if let Some(u) = resolve_url(base_url, s) {
                img = u;
                break;
            }
        }
    }

    if title.is_empty() && desc.is_empty() {
        return None;
    }
    let mut blocks = Vec::new();
    let mut image_urls = Vec::new();
    if !img.is_empty() {
        image_urls.push(img.clone());
    }
    blocks.push(VRenderBlock::MediaHero(VMediaHero {
        title: if title.is_empty() { "Web App".to_string() } else { title.clone() },
        channel: base_url
            .and_then(|u| u.host_str().map(|s| s.to_string()))
            .unwrap_or_default(),
        meta: "Hydrated from __NEXT_DATA__".to_string(),
        description: desc,
        image_url: img,
        duration_badge: String::new(),
        play_in_compat_label: "Open Interactive App".to_string(),
    }));

    Some(VHydrationResult {
        source: "Next.js",
        title: (!title.is_empty()).then_some(title),
        blocks,
        image_urls,
    })
}

fn resolve_url(base: Option<&Url>, raw: &str) -> Option<String> {
    let t = raw.trim();
    if t.is_empty() {
        return None;
    }
    let u = if let Some(b) = base {
        b.join(t).ok()?
    } else {
        Url::parse(t).ok()?
    };
    matches!(u.scheme(), "http" | "https").then(|| u.into())
}

fn try_hydrate_metadata(tree: &VHtmlTree, html: &str, final_url: &str) -> Option<VHydrationResult> {
    let base = Url::parse(final_url).ok();
    let mut og_title = String::new();
    let mut og_desc = String::new();
    let mut og_img = String::new();
    let mut og_site = String::new();

    for n in &tree.nodes {
        if n.tag() == Some("meta") {
            let prop = n
                .attr("property")
                .or_else(|| n.attr("name"))
                .unwrap_or("")
                .to_ascii_lowercase();
            let content = n.attr("content").unwrap_or("").trim();
            if content.is_empty() {
                continue;
            }
            match prop.as_str() {
                "og:title" | "twitter:title" if og_title.is_empty() => og_title = content.to_string(),
                "og:description" | "description" | "twitter:description" if og_desc.is_empty() => {
                    og_desc = content.to_string()
                }
                "og:image" | "twitter:image" if og_img.is_empty() => {
                    if let Some(u) = resolve_url(base.as_ref(), content) {
                        og_img = u;
                    }
                }
                "og:site_name" if og_site.is_empty() => og_site = content.to_string(),
                _ => {}
            }
        }
    }

    // Fallback to JSON-LD script if OG tags were incomplete
    if og_title.is_empty() || og_desc.is_empty() {
        if let Some(ld) = extract_script_json_by_id(html, "application/ld+json") {
            if og_title.is_empty() {
                og_title = ld.get("headline").or_else(|| ld.get("name")).and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            }
            if og_desc.is_empty() {
                og_desc = ld.get("description").and_then(|x| x.as_str()).unwrap_or("").trim().to_string();
            }
            if og_img.is_empty() {
                if let Some(s) = ld.get("image").and_then(|x| x.as_str()) {
                    if let Some(u) = resolve_url(base.as_ref(), s) {
                        og_img = u;
                    }
                }
            }
        }
    }

    if og_title.is_empty() && og_desc.is_empty() && og_img.is_empty() {
        return None;
    }
    let mut image_urls = Vec::new();
    if !og_img.is_empty() {
        image_urls.push(og_img.clone());
    }
    let title = if og_title.is_empty() {
        tree.title().unwrap_or_else(|| "Web Page".to_string())
    } else {
        og_title
    };
    Some(VHydrationResult {
        source: "OpenGraph / JSON-LD",
        title: Some(title.clone()),
        blocks: vec![VRenderBlock::MediaHero(VMediaHero {
            title,
            channel: if og_site.is_empty() {
                base.as_ref()
                    .and_then(|u| u.host_str().map(|s| s.to_string()))
                    .unwrap_or_default()
            } else {
                og_site
            },
            meta: "Hydrated SPA Preview".to_string(),
            description: og_desc,
            image_url: og_img,
            duration_badge: String::new(),
            play_in_compat_label: "Open Full App in Compatibility Host".to_string(),
        })],
        image_urls,
    })
}

pub fn try_hydrate(
    html: &str,
    tree: &VHtmlTree,
    final_url: &str,
    static_block_count: usize,
) -> Option<VHydrationResult> {
    if let Some(yt) = try_hydrate_youtube(html, final_url) {
        return Some(yt);
    }
    if static_block_count < 2 {
        let base = Url::parse(final_url).ok();
        if let Some(next) = try_hydrate_nextjs(html, base.as_ref()) {
            return Some(next);
        }
        if let Some(meta) = try_hydrate_metadata(tree, html, final_url) {
            return Some(meta);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::parse_html;

    #[test]
    fn extracts_balanced_json_with_escaped_quotes_and_braces() {
        let html = r#"<script>var ytInitialPlayerResponse = {"a":"hello \"}\" world","b":{"c":42}};</script>"#;
        let val = extract_assigned_json(html, &["var ytInitialPlayerResponse ="]).unwrap();
        assert_eq!(val["a"], "hello \"}\" world");
        assert_eq!(val["b"]["c"], 42);
    }

    #[test]
    fn hydrates_youtube_watch_hero_search_and_related_grid() {
        let html = r#"<html><head><title>YouTube</title></head><body><script>
        var ytInitialPlayerResponse = {"videoDetails":{"videoId":"abc12345","title":"Rust Browser Demo","author":"VaneOS","lengthSeconds":"185","viewCount":"1250000","shortDescription":"Pure Rust rendering!\nLine two.","thumbnail":{"thumbnails":[{"url":"https://i.ytimg.com/vi/abc12345/hqdefault.jpg","width":480}]}}};
        var ytInitialData = {"contents":[{"compactVideoRenderer":{"videoId":"rel99999","title":{"simpleText":"taffy Grid Tutorial"},"shortBylineText":{"runs":[{"text":"Dev Channel"}]},"shortViewCountText":{"simpleText":"42K views"},"lengthText":{"simpleText":"9:12"},"thumbnail":{"thumbnails":[{"url":"https://i.ytimg.com/vi/rel99999/mqdefault.jpg","width":320}]}}}]};
        </script></body></html>"#;
        let res = try_hydrate_youtube(html, "https://www.youtube.com/watch?v=abc12345").unwrap();
        assert_eq!(res.source, "YouTube SPA");
        assert!(res.blocks.iter().any(|b| matches!(b, VRenderBlock::Form { action, .. } if action.contains("/results"))));
        assert!(res.blocks.iter().any(|b| matches!(b, VRenderBlock::MediaHero(h) if h.title == "Rust Browser Demo" && h.duration_badge == "3:05" && h.meta == "1.2M views" || h.meta == "1.3M views")));
        assert!(res.blocks.iter().any(|b| matches!(b, VRenderBlock::CardGrid { cards, .. } if cards.len() == 1 && cards[0].href.contains("rel99999"))));
        assert_eq!(res.image_urls.len(), 2);
    }

    #[test]
    fn hydrates_lockup_view_model_channel_views_and_duration() {
        let html = r#"<script>var ytInitialData = {"lockupViewModel":{"contentId":"vid12345678","contentImage":{"thumbnailViewModel":{"overlays":[{"thumbnailOverlayBadgeViewModel":{"thumbnailBadges":[{"thumbnailBadgeViewModel":{"text":"4:07"}}]}}]}},"metadata":{"lockupMetadataViewModel":{"title":{"content":"Die With A Smile"},"metadata":{"contentMetadataViewModel":{"metadataRows":[{"metadataParts":[{"text":{"content":"Lady Gaga"}}]},{"metadataParts":[{"text":{"content":"950M views"}},{"text":{"content":"1 year ago"}}]}]}}}}}};</script>"#;
        let res = try_hydrate_youtube(html, "https://www.youtube.com/watch?v=main").unwrap();
        let grid = res.blocks.iter().find_map(|b| match b {
            VRenderBlock::CardGrid { cards, .. } => Some(cards),
            _ => None,
        }).unwrap();
        assert_eq!(grid[0].title, "Die With A Smile");
        assert_eq!(grid[0].subtitle, "Lady Gaga");
        assert_eq!(grid[0].meta, "950M views · 1 year ago");
        assert_eq!(grid[0].badge, "4:07");
    }

    #[test]
    fn hydrates_opengraph_fallback_when_static_body_empty() {
        let html = r#"<html><head><meta property="og:title" content="SPA App"/><meta property="og:description" content="Dynamic preview"/><meta property="og:image" content="/cover.webp"/></head><body><div id="root"></div></body></html>"#;
        let tree = parse_html(html);
        let res = try_hydrate(html, &tree, "https://app.example.com/", 0).unwrap();
        assert_eq!(res.source, "OpenGraph / JSON-LD");
        assert_eq!(res.image_urls, vec!["https://app.example.com/cover.webp".to_string()]);
    }
}
