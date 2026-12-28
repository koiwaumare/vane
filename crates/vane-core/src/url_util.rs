use url::Url;

use crate::model::{SearchEngine, VeilRegion, VeilSearchEngine};

pub fn is_vane_url(raw_url: &str) -> bool {
    raw_url.trim().to_ascii_lowercase().starts_with("vane://")
}

pub fn normalize_input_url(raw: &str) -> String {
    normalize_input_url_with_engine(raw, SearchEngine::Google)
}

pub fn normalize_input_url_with_engine(raw: &str, engine: SearchEngine) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "vane://newtab".to_string();
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("vane://")
        || lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("file://")
        || lower.starts_with("view-source:")
        || lower.starts_with("about:")
    {
        return trimmed.to_string();
    }
    if !trimmed.contains(' ') && (trimmed.contains('.') || trimmed.starts_with("localhost")) {
        let scheme = if trimmed.starts_with("localhost") || trimmed.starts_with("127.0.0.1") {
            "http"
        } else {
            "https"
        };
        return format!("{scheme}://{trimmed}");
    }
    let query = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect::<String>();
    engine.search_url(&query)
}

/// Normalizes omnibox/homepage input specifically for **Vane Veil** private tabs,
/// routing queries through community uncensored engines or global NCR Google.
pub fn normalize_input_url_for_veil(
    raw: &str,
    engine: VeilSearchEngine,
    region: VeilRegion,
    custom_template: &str,
) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "vane://newtab".to_string();
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("vane://")
        || lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("file://")
        || lower.starts_with("view-source:")
        || lower.starts_with("about:")
    {
        return trimmed.to_string();
    }
    if !trimmed.contains(' ') && (trimmed.contains('.') || trimmed.starts_with("localhost")) {
        let scheme = if trimmed.starts_with("localhost") || trimmed.starts_with("127.0.0.1") {
            "http"
        } else {
            "https"
        };
        return format!("{scheme}://{trimmed}");
    }
    let query = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect::<String>();
    engine.search_url(&query, region.gl_code(), custom_template)
}

pub fn extract_host(raw_url: &str) -> Option<String> {
    if is_vane_url(raw_url) {
        return None;
    }
    let parsed = Url::parse(raw_url).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    Some(host.strip_prefix("www.").unwrap_or(&host).to_string())
}

/// Returns the human badge label when quick-searching within the active site.
pub fn site_search_label(active_url: &str) -> Option<String> {
    let host = extract_host(active_url)?;
    let label = if host == "music.youtube.com" {
        "YouTube Music".to_string()
    } else if host.ends_with("youtube.com") || host == "youtu.be" {
        "YouTube".to_string()
    } else if host.ends_with("github.com") {
        "GitHub".to_string()
    } else if host.ends_with("reddit.com") {
        "Reddit".to_string()
    } else if host.ends_with("wikipedia.org") {
        "Wikipedia".to_string()
    } else if host == "x.com" || host == "twitter.com" {
        "X".to_string()
    } else if host.ends_with("twitch.tv") {
        "Twitch".to_string()
    } else if host.ends_with("spotify.com") {
        "Spotify".to_string()
    } else if host.contains("amazon.") {
        "Amazon".to_string()
    } else if host.contains("google.") {
        "Google".to_string()
    } else if host.ends_with("bing.com") {
        "Bing".to_string()
    } else if host.ends_with("duckduckgo.com") {
        "DuckDuckGo".to_string()
    } else {
        format!("Site: {host}")
    };
    Some(label)
}

/// Resolves a query from the Ctrl+Space search box: searches directly inside
/// recognized active sites (YouTube, GitHub, Reddit, etc.) or scopes to `site:host`
/// when `site_scoped` is true; otherwise opens direct URLs or uses universal search.
pub fn resolve_quick_search_url(
    active_url: &str,
    raw_query: &str,
    site_scoped: bool,
    default_engine: SearchEngine,
) -> String {
    let trimmed = raw_query.trim();
    if trimmed.is_empty() {
        return "vane://newtab".to_string();
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("vane://")
        || lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("file://")
        || lower.starts_with("view-source:")
    {
        return trimmed.to_string();
    }
    if !trimmed.contains(' ') && (trimmed.contains('.') || trimmed.starts_with("localhost")) {
        return normalize_input_url_with_engine(trimmed, default_engine);
    }
    let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
    if site_scoped {
        if let Some(host) = extract_host(active_url) {
            if host == "music.youtube.com" {
                return format!("https://music.youtube.com/search?q={encoded}");
            }
            if host.ends_with("youtube.com") || host == "youtu.be" {
                return format!("https://www.youtube.com/results?search_query={encoded}");
            }
            if host.ends_with("github.com") {
                return format!("https://github.com/search?q={encoded}");
            }
            if host.ends_with("reddit.com") {
                return format!("https://www.reddit.com/search/?q={encoded}");
            }
            if host.ends_with("wikipedia.org") {
                return format!("https://en.wikipedia.org/w/index.php?search={encoded}");
            }
            if host == "x.com" || host == "twitter.com" {
                return format!("https://x.com/search?q={encoded}");
            }
            if host.ends_with("twitch.tv") {
                return format!("https://www.twitch.tv/search?term={encoded}");
            }
            if host.ends_with("spotify.com") {
                let path_q = encoded.replace('+', "%20");
                return format!("https://open.spotify.com/search/{path_q}");
            }
            if host.contains("amazon.") {
                return format!("https://www.amazon.com/s?k={encoded}");
            }
            if host.contains("google.") {
                return SearchEngine::Google.search_url(&encoded);
            }
            if host.ends_with("bing.com") {
                return SearchEngine::Bing.search_url(&encoded);
            }
            if host.ends_with("duckduckgo.com") {
                return SearchEngine::DuckDuckGo.search_url(&encoded);
            }
            let scoped_q: String = url::form_urlencoded::byte_serialize(
                format!("site:{host} {trimmed}").as_bytes(),
            )
            .collect();
            return default_engine.search_url(&scoped_q);
        }
    }
    default_engine.search_url(&encoded)
}

pub fn short_title_for_url(raw_url: &str) -> String {
    let lower = raw_url.trim().to_ascii_lowercase();
    match lower.as_str() {
        "about:blank" | "vane://newtab" => return "New Tab".to_string(),
        "vane://extensions" => return "Extensions".to_string(),
        "vane://history" => return "History".to_string(),
        "vane://downloads" => return "Downloads".to_string(),
        "vane://settings" => return "Settings".to_string(),
        "vane://notes" => return "Vane Notes".to_string(),
        "vane://captures" => return "Vane Capture".to_string(),
        _ => {}
    }
    if lower.starts_with("view-source:") {
        let inner = raw_url.trim()[12..].trim();
        return format!("Source: {}", short_title_for_url(inner));
    }
    if is_vane_url(raw_url) {
        let name = raw_url.trim().trim_start_matches("vane://");
        return if name.is_empty() {
            "Vane".to_string()
        } else {
            name.to_string()
        };
    }
    if let Some(host) = extract_host(raw_url) {
        return host;
    }
    if raw_url.len() > 24 {
        format!("{}...", &raw_url[..21])
    } else {
        raw_url.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_domains_queries_vane_and_localhost() {
        assert_eq!(normalize_input_url(""), "vane://newtab");
        assert_eq!(normalize_input_url("vane://settings"), "vane://settings");
        assert_eq!(normalize_input_url("example.com"), "https://example.com");
        assert_eq!(
            normalize_input_url("view-source:https://example.com/"),
            "view-source:https://example.com/"
        );
        assert_eq!(
            short_title_for_url("view-source:https://example.com/"),
            "Source: example.com"
        );
        assert_eq!(
            normalize_input_url("localhost:3000"),
            "http://localhost:3000"
        );
        assert!(
            normalize_input_url("rust browser")
                .starts_with("https://www.google.com/search?gl=us&hl=en&pws=0&safe=off&nfpr=1&gws_rd=cr&q=")
        );
        assert!(
            normalize_input_url_with_engine("rust browser", SearchEngine::DuckDuckGo)
                .starts_with("https://duckduckgo.com/?q=")
        );
        assert!(
            normalize_input_url_with_engine("rust browser", SearchEngine::Brave)
                .starts_with("https://search.brave.com/search?q=")
        );
        assert_eq!(
            resolve_quick_search_url(
                "https://www.youtube.com/watch?v=123",
                "ariana grande",
                true,
                SearchEngine::Google
            ),
            "https://www.youtube.com/results?search_query=ariana+grande"
        );
        assert!(
            resolve_quick_search_url("vane://newtab", "rust browser", true, SearchEngine::Google)
                .starts_with("https://www.google.com/search?gl=us&hl=en&pws=0&safe=off&nfpr=1&gws_rd=cr&q=")
        );
        assert!(
            resolve_quick_search_url(
                "https://doc.rust-lang.org/std/",
                "hashmap",
                true,
                SearchEngine::Google
            )
            .contains("site%3Adoc.rust-lang.org+hashmap")
        );
    }

    #[test]
    fn handles_vane_titles_and_hosts() {
        assert!(is_vane_url("vane://settings"));
        assert_eq!(short_title_for_url("vane://newtab"), "New Tab");
        assert_eq!(short_title_for_url("vane://history"), "History");
        assert_eq!(short_title_for_url("vane://downloads"), "Downloads");
        assert_eq!(short_title_for_url("vane://extensions"), "Extensions");
        assert_eq!(extract_host("vane://settings"), None);
        assert_eq!(
            extract_host("https://www.rust-lang.org/learn").as_deref(),
            Some("rust-lang.org")
        );
    }
}
