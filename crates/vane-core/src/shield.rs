use url::Url;

pub const BUILTIN_BLOCKED_HOSTS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "google-analytics.com",
    "googletagmanager.com",
    "adservice.google.com",
    "connect.facebook.net",
    "ads.twitter.com",
    "ads-api.twitter.com",
    "analytics.tiktok.com",
    "hotjar.com",
    "mixpanel.com",
    "segment.io",
    "taboola.com",
    "outbrain.com",
    "criteo.com",
    "scorecardresearch.com",
    "quantserve.com",
    "amazon-adsystem.com",
];

pub const BUILTIN_BLOCKED_PATHS: &[&str] = &[
    "/pagead/",
    "/adserver",
    "/ads.js",
    "/gtag/js",
];

pub const BUILTIN_POPUP_AD_HOSTS: &[&str] = &[
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "adsterra.com",
    "exoclick.com",
    "juicyads.com",
    "mgid.com",
    "revcontent.com",
    "clickadu.com",
    "hilltopads.com",
    "monetag.com",
    "admaven.com",
    "trafficjunky.com",
    "onclickalgo.com",
    "betterbanners.org",
    "doubleclick.net",
    "googlesyndication.com",
    "adservice.google.com",
    "taboola.com",
    "outbrain.com",
    "criteo.com",
    "adskeeper.com",
    "zeroredirect.com",
    "realsrv.com",
    "tsyndicate.com",
    "onclasrv.com",
];

pub const BUILTIN_POPUP_PATTERNS: &[&str] = &[
    "/popunder",
    "/clickunder",
    "/aclk",
    "/adclick",
    "/pagead/",
    "utm_source=pop",
    "ad_type=pop",
];

pub struct ShieldEngine;

impl ShieldEngine {
    pub fn should_block_popup(
        popup_url: &str,
        opener_url: &str,
        enabled: bool,
        custom_hosts: &[String],
    ) -> Option<String> {
        if !enabled {
            return None;
        }
        let lower = popup_url.trim().to_ascii_lowercase();
        if lower.is_empty() {
            return None;
        }
        let opener_is_internal = opener_url.is_empty()
            || opener_url.starts_with("vane://")
            || opener_url.starts_with("chrome-extension://")
            || opener_url == "about:blank";

        if lower.starts_with("javascript:") || lower.starts_with("data:") {
            return Some("script-popup".to_string());
        }
        if lower == "about:blank" && !opener_is_internal {
            return Some("blank-popup".to_string());
        }
        if let Ok(parsed) = Url::parse(&lower) {
            if let Some(host) = parsed.host_str() {
                for custom in custom_hosts {
                    let trimmed = custom.trim().to_ascii_lowercase();
                    if !trimmed.is_empty() && host_matches(host, &trimmed) {
                        return Some(trimmed);
                    }
                }
                for blocked in BUILTIN_POPUP_AD_HOSTS {
                    if host_matches(host, blocked) {
                        return Some((*blocked).to_string());
                    }
                }
                for blocked in BUILTIN_BLOCKED_HOSTS {
                    if host_matches(host, blocked) {
                        return Some((*blocked).to_string());
                    }
                }
            }
            let full = format!("{}?{}", parsed.path(), parsed.query().unwrap_or(""));
            for pat in BUILTIN_POPUP_PATTERNS {
                if full.contains(pat) {
                    return Some((*pat).to_string());
                }
            }
        }
        None
    }
    pub fn should_block(raw_url: &str, enabled: bool, custom_hosts: &[String]) -> Option<String> {
        if !enabled {
            return None;
        }
        let parsed = Url::parse(raw_url).ok()?;
        let host = parsed.host_str()?.to_ascii_lowercase();

        for custom in custom_hosts {
            let trimmed = custom.trim().to_ascii_lowercase();
            if trimmed.is_empty() {
                continue;
            }
            if host_matches(&host, &trimmed) {
                return Some(trimmed);
            }
        }

        for blocked in BUILTIN_BLOCKED_HOSTS {
            if host_matches(&host, blocked) {
                return Some((*blocked).to_string());
            }
        }

        let path = parsed.path().to_ascii_lowercase();
        for pat in BUILTIN_BLOCKED_PATHS {
            if path.contains(pat) {
                return Some((*pat).to_string());
            }
        }

        None
    }

    pub fn build_webview_init_script(enabled: bool, custom_hosts: &[String]) -> String {
        Self::build_webview_init_script_with_cosmetics(enabled, 2, custom_hosts, &[])
    }

    /// Extended shield & cosmetic filter injection supporting uBOL-style per-site
    /// filtering levels (`0=Off, 1=Basic, 2=Optimal, 3=Complete`), saved CSS
    /// cosmetic filter selectors, and in-page `window.open` ad popup interception.
    pub fn build_webview_init_script_with_cosmetics(
        enabled: bool,
        site_mode: u8,
        custom_hosts: &[String],
        cosmetic_selectors: &[String],
    ) -> String {
        if !enabled || site_mode == 0 {
            return String::new();
        }
        let mut all_hosts: Vec<String> = BUILTIN_BLOCKED_HOSTS
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        for h in BUILTIN_POPUP_AD_HOSTS {
            let s = (*h).to_string();
            if !all_hosts.contains(&s) {
                all_hosts.push(s);
            }
        }
        for h in custom_hosts {
            let t = h.trim().to_ascii_lowercase();
            if !t.is_empty() && !all_hosts.contains(&t) {
                all_hosts.push(t);
            }
        }
        let hosts_json = serde_json::to_string(&all_hosts).unwrap_or_else(|_| "[]".to_string());
        let paths_json =
            serde_json::to_string(BUILTIN_BLOCKED_PATHS).unwrap_or_else(|_| "[]".to_string());
        let popup_pats_json =
            serde_json::to_string(BUILTIN_POPUP_PATTERNS).unwrap_or_else(|_| "[]".to_string());
        let cosmetics_json =
            serde_json::to_string(cosmetic_selectors).unwrap_or_else(|_| "[]".to_string());
        let intercept_popups = if site_mode >= 2 { "true" } else { "false" };

        format!(
            r#"(function() {{
  if (window.__vaneShieldInstalled) return;
  window.__vaneShieldInstalled = true;
  const blockedHosts = {hosts_json};
  const blockedPaths = {paths_json};
  const popupPatterns = {popup_pats_json};
  const cosmeticRules = {cosmetics_json};
  const blockPopups = {intercept_popups};

  function injectCosmetics() {{
    try {{
      if (!cosmeticRules || !cosmeticRules.length) return;
      let st = document.getElementById("vane-cosmetic-rules");
      if (!st) {{
        st = document.createElement("style");
        st.id = "vane-cosmetic-rules";
        (document.head || document.documentElement).appendChild(st);
      }}
      st.textContent = cosmeticRules.map(function(s) {{ return s + " {{ display: none !important; }}"; }}).join("\n");
    }} catch (_) {{}}
  }}
  if (document.documentElement) injectCosmetics();
  document.addEventListener("DOMContentLoaded", injectCosmetics, {{ once: true }});

  function matchBlocked(raw) {{
    try {{
      const u = new URL(raw, window.location.href);
      const h = (u.hostname || "").toLowerCase();
      for (const b of blockedHosts) {{
        if (h === b || h.endsWith("." + b)) return b;
      }}
      const p = (u.pathname || "").toLowerCase();
      for (const pat of blockedPaths) {{
        if (p.includes(pat)) return pat;
      }}
    }} catch (_) {{}}
    return null;
  }}
  function matchPopup(raw) {{
    const s = String(raw || "").trim().toLowerCase();
    if (!s) return null;
    if (s.startsWith("javascript:") || s.startsWith("data:")) return "script-popup";
    const rule = matchBlocked(s);
    if (rule) return rule;
    for (const pat of popupPatterns) {{
      if (s.includes(pat)) return pat;
    }}
    return null;
  }}
  function report(rule) {{
    try {{
      if (window.ipc && window.ipc.postMessage) {{
        window.ipc.postMessage("vane_blocked:" + rule);
      }}
    }} catch (_) {{}}
  }}
  if (blockPopups && window.open) {{
    const origWinOpen = window.open.bind(window);
    window.open = function(url, target, features) {{
      const hit = matchPopup(url);
      if (hit) {{
        try {{
          if (window.ipc && window.ipc.postMessage) {{
            window.ipc.postMessage("vane_popup_blocked:" + hit);
          }}
        }} catch (_) {{}}
        return null;
      }}
      return origWinOpen(url, target, features);
    }};
  }}
  const origFetch = window.fetch;
  if (origFetch) {{
    window.fetch = function(input, init) {{
      const url = (typeof input === "string") ? input : (input && input.url ? input.url : "");
      const rule = matchBlocked(url);
      if (rule) {{
        report(rule);
        return Promise.resolve(new Response("", {{ status: 204, statusText: "Blocked by Vane Shield" }}));
      }}
      return origFetch.apply(this, arguments);
    }};
  }}
  const origOpen = XMLHttpRequest.prototype.open;
  XMLHttpRequest.prototype.open = function(method, url) {{
    const rule = matchBlocked(String(url || ""));
    if (rule) {{
      report(rule);
      this.__vaneBlocked = true;
    }}
    return origOpen.apply(this, arguments);
  }};
  const origSend = XMLHttpRequest.prototype.send;
  XMLHttpRequest.prototype.send = function() {{
    if (this.__vaneBlocked) return;
    return origSend.apply(this, arguments);
  }};
  if (navigator.sendBeacon) {{
    const origBeacon = navigator.sendBeacon.bind(navigator);
    navigator.sendBeacon = function(url, data) {{
      const rule = matchBlocked(String(url || ""));
      if (rule) {{
        report(rule);
        return true;
      }}
      return origBeacon(url, data);
    }};
  }}
}})();"#
        )
    }
}

fn host_matches(host: &str, rule: &str) -> bool {
    host == rule || host.ends_with(&format!(".{rule}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_builtin_subdomains_paths_and_custom_hosts() {
        assert_eq!(
            ShieldEngine::should_block("https://stats.doubleclick.net/r.js", true, &[]),
            Some("doubleclick.net".to_string())
        );
        assert_eq!(
            ShieldEngine::should_block("https://example.com/pagead/view", true, &[]),
            Some("/pagead/".to_string())
        );
        assert_eq!(
            ShieldEngine::should_block(
                "https://tracker.local/ping",
                true,
                &["tracker.local".to_string()]
            ),
            Some("tracker.local".to_string())
        );
        assert_eq!(
            ShieldEngine::should_block("https://www.rust-lang.org/", true, &[]),
            None
        );
        assert_eq!(
            ShieldEngine::should_block("https://doubleclick.net/ad", false, &[]),
            None
        );
    }

    #[test]
    fn generates_non_empty_init_script_when_enabled() {
        let js = ShieldEngine::build_webview_init_script(true, &["ads.example".to_string()]);
        assert!(js.contains("ads.example"));
        assert!(js.contains("vane_blocked:"));
        assert!(ShieldEngine::build_webview_init_script(false, &[]).is_empty());
        assert!(ShieldEngine::build_webview_init_script_with_cosmetics(true, 0, &[], &[]).is_empty());
        let cos = ShieldEngine::build_webview_init_script_with_cosmetics(
            true,
            2,
            &[],
            &[".ad-banner".to_string()],
        );
        assert!(cos.contains(".ad-banner"));
        assert!(cos.contains("vane_popup_blocked:"));
    }

    #[test]
    fn blocks_ad_popups_and_allows_normal_links() {
        assert!(ShieldEngine::should_block_popup(
            "https://s.popads.net/pop.js",
            "https://www.freeconvert.com/",
            true,
            &[]
        )
        .is_some());
        assert!(ShieldEngine::should_block_popup(
            "https://example.com/popunder?ref=1",
            "https://example.com/",
            true,
            &[]
        )
        .is_some());
        assert_eq!(
            ShieldEngine::should_block_popup(
                "about:blank",
                "https://www.freeconvert.com/",
                true,
                &[]
            ),
            Some("blank-popup".to_string())
        );
        assert_eq!(
            ShieldEngine::should_block_popup(
                "https://github.com/koiwaumare/vane",
                "https://example.com/",
                true,
                &[]
            ),
            None
        );
        assert_eq!(
            ShieldEngine::should_block_popup(
                "https://s.popads.net/pop.js",
                "https://example.com/",
                false,
                &[]
            ),
            None
        );
    }
}

