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

pub struct ShieldEngine;

impl ShieldEngine {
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
        if !enabled {
            return String::new();
        }
        let mut all_hosts: Vec<String> = BUILTIN_BLOCKED_HOSTS
            .iter()
            .map(|s| (*s).to_string())
            .collect();
        for h in custom_hosts {
            let t = h.trim().to_ascii_lowercase();
            if !t.is_empty() && !all_hosts.contains(&t) {
                all_hosts.push(t);
            }
        }
        let hosts_json = serde_json::to_string(&all_hosts).unwrap_or_else(|_| "[]".to_string());
        let paths_json =
            serde_json::to_string(BUILTIN_BLOCKED_PATHS).unwrap_or_else(|_| "[]".to_string());

        format!(
            r#"(function() {{
  if (window.__vaneShieldInstalled) return;
  window.__vaneShieldInstalled = true;
  const blockedHosts = {hosts_json};
  const blockedPaths = {paths_json};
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
  function report(rule) {{
    try {{
      if (window.ipc && window.ipc.postMessage) {{
        window.ipc.postMessage("vane_blocked:" + rule);
      }}
    }} catch (_) {{}}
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
    }
}

