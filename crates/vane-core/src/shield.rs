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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecurityDefenseConfig {
    pub level: u8,
    pub transient_activation: bool,
    pub invisible_overlays: bool,
    pub enforce_noopener: bool,
    pub cross_origin_iframes: bool,
    pub abusive_enforcement: bool,
    pub abusive_sites: Vec<String>,
}

impl Default for SecurityDefenseConfig {
    fn default() -> Self {
        Self {
            level: 1,
            transient_activation: true,
            invisible_overlays: true,
            enforce_noopener: true,
            cross_origin_iframes: true,
            abusive_enforcement: true,
            abusive_sites: Vec::new(),
        }
    }
}

pub struct ShieldEngine;

impl ShieldEngine {
    /// Upgrades public `http://` URLs to `https://` when HTTPS-First is enabled,
    /// leaving localhost, loopback, private LAN ranges, and internal `vane://` URLs untouched.
    pub fn upgrade_to_https_if_enabled(raw_url: &str, always_https: bool) -> String {
        if !always_https {
            return raw_url.to_string();
        }
        let trimmed = raw_url.trim();
        let Ok(mut parsed) = Url::parse(trimmed) else {
            return raw_url.to_string();
        };
        if parsed.scheme() != "http" {
            return raw_url.to_string();
        }
        let host = parsed.host_str().unwrap_or("").to_ascii_lowercase();
        let is_local = host.is_empty()
            || host == "localhost"
            || host == "127.0.0.1"
            || host == "::1"
            || host == "[::1]"
            || host.ends_with(".local")
            || host.starts_with("10.")
            || host.starts_with("192.168.")
            || (host.starts_with("172.")
                && host
                    .split('.')
                    .nth(1)
                    .and_then(|s| s.parse::<u8>().ok())
                    .is_some_and(|n| (16..=31).contains(&n)));
        if is_local {
            return raw_url.to_string();
        }
        if parsed.set_scheme("https").is_ok() {
            parsed.to_string()
        } else {
            raw_url.to_string()
        }
    }

    /// Generates an idempotent anti-popunder, clickjacking, tabnabbing, and invisible-overlay
    /// defense script enforcing modern browser protections inside WebView2 tabs.
    pub fn build_security_defense_script(cfg: &SecurityDefenseConfig) -> String {
        if cfg.level == 0 {
            return String::new();
        }
        let abusive_json = serde_json::to_string(
            &cfg.abusive_sites
                .iter()
                .map(|s| s.trim().to_ascii_lowercase())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>(),
        )
        .unwrap_or_else(|_| "[]".to_string());
        let strict = if cfg.level >= 2 { "true" } else { "false" };
        let use_ta = if cfg.transient_activation { "true" } else { "false" };
        let use_ov = if cfg.invisible_overlays { "true" } else { "false" };
        let use_no = if cfg.enforce_noopener { "true" } else { "false" };
        let use_if = if cfg.cross_origin_iframes { "true" } else { "false" };
        let use_ab = if cfg.abusive_enforcement { "true" } else { "false" };

        format!(
            r#"(function() {{
  if (window.__vaneSecDefenseInstalled) return;
  window.__vaneSecDefenseInstalled = true;
  const CFG = {{
    strict: {strict},
    transientActivation: {use_ta},
    invisibleOverlays: {use_ov},
    enforceNoopener: {use_no},
    crossOriginIframes: {use_if},
    abusiveEnforcement: {use_ab},
    abusiveSites: {abusive_json}
  }};
  function report(reason) {{
    try {{
      if (window.ipc && window.ipc.postMessage) {{
        window.ipc.postMessage("vane_popup_blocked:" + reason);
      }}
    }} catch (_) {{}}
  }}
  const curHost = (location.hostname || "").toLowerCase();
  function isFlaggedHost(h) {{
    for (let i = 0; i < CFG.abusiveSites.length; i++) {{
      const b = CFG.abusiveSites[i];
      if (h === b || h.endsWith("." + b)) return true;
    }}
    return false;
  }}
  let activationExpires = 0;
  let strikes = isFlaggedHost(curHost) ? 99 : 0;
  const isAbusive = function() {{
    return CFG.abusiveEnforcement && (strikes >= 2 || isFlaggedHost(curHost));
  }};

  // 1. Transient User Activation (single-use 1000ms token from trusted gesture)
  function armGesture(ev) {{
    if (ev && ev.isTrusted) {{
      activationExpires = Date.now() + (CFG.strict ? 750 : 1000);
    }}
  }}
  window.addEventListener("pointerdown", armGesture, true);
  window.addEventListener("keydown", armGesture, true);
  window.addEventListener("click", armGesture, true);

  // 2. Wrap window.open for Transient Activation & Abusive Experience Enforcement
  if ((CFG.transientActivation || CFG.abusiveEnforcement) && typeof window.open === "function") {{
    const prevOpen = window.open;
    window.open = function(url, target, features) {{
      if (isAbusive()) {{
        report("abusive-site");
        return null;
      }}
      if (CFG.transientActivation) {{
        if (Date.now() > activationExpires) {{
          strikes++;
          report("transient-activation");
          return null;
        }}
        // Consume token immediately so one click can never spawn multiple tabs
        activationExpires = 0;
      }}
      const opened = prevOpen.apply(this, arguments);
      if (opened && CFG.enforceNoopener) {{
        try {{ opened.opener = null; }} catch (_) {{}}
      }}
      return opened;
    }};
  }}

  // 3. First-Party Invisible Overlay Neutralizer
  function neutralizeOverlay(ev) {{
    if (!CFG.invisibleOverlays || !ev || !ev.isTrusted) return;
    const el = ev.target;
    if (!el || el.nodeType !== 1) return;
    const tag = (el.tagName || "").toUpperCase();
    if (tag === "A" || tag === "BUTTON" || tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT" || tag === "VIDEO" || tag === "AUDIO" || tag === "CANVAS") return;
    try {{
      const cs = getComputedStyle(el);
      if (cs.position !== "fixed" && cs.position !== "absolute") return;
      const z = parseInt(cs.zIndex, 10);
      if (!Number.isFinite(z) || z < 20) return;
      const r = el.getBoundingClientRect();
      if (r.width < 120 || r.height < 80) return;
      const vpArea = Math.max(1, window.innerWidth * window.innerHeight);
      const big = (r.width * r.height) / vpArea >= (CFG.strict ? 0.25 : 0.35);
      const bg = cs.backgroundColor || "";
      const transparent = parseFloat(cs.opacity || "1") < 0.08 || bg === "transparent" || bg === "rgba(0, 0, 0, 0)";
      if (!transparent) return;
      const empty = (el.textContent || "").trim().length === 0 && el.querySelectorAll("img,svg,video,button,input,a").length === 0;
      let overMedia = false;
      if (!big) {{
        const meds = document.querySelectorAll("video,iframe");
        for (let i = 0; i < meds.length; i++) {{
          const m = meds[i].getBoundingClientRect();
          if (m.width > 80 && m.height > 60 && r.left <= m.right && r.right >= m.left && r.top <= m.bottom && r.bottom >= m.top) {{
            overMedia = true;
            break;
          }}
        }}
      }}
      if (empty && (big || overMedia)) {{
        el.style.setProperty("pointer-events", "none", "important");
        strikes++;
        ev.stopPropagation();
        ev.preventDefault();
        report("invisible-overlay");
      }}
    }} catch (_) {{}}
  }}
  if (CFG.invisibleOverlays) {{
    window.addEventListener("pointerdown", neutralizeOverlay, true);
    window.addEventListener("click", neutralizeOverlay, true);
  }}

  // 4. Default rel="noopener noreferrer" (anti-tabnabbing)
  function hardenAnchor(a) {{
    if (!a || !a.getAttribute) return;
    if ((a.getAttribute("target") || "").toLowerCase() === "_blank") {{
      const rel = (a.getAttribute("rel") || "").toLowerCase();
      const parts = rel ? rel.split(/\s+/) : [];
      if (!parts.includes("noopener")) parts.push("noopener");
      if (!parts.includes("noreferrer")) parts.push("noreferrer");
      a.setAttribute("rel", parts.join(" ").trim());
    }}
  }}
  if (CFG.enforceNoopener) {{
    window.addEventListener("click", function(ev) {{
      const a = ev.target && ev.target.closest ? ev.target.closest('a[target="_blank"]') : null;
      if (a) hardenAnchor(a);
    }}, true);
  }}

  // 5. Cross-Origin iframe top-navigation hijack guard
  function hardenIframe(f) {{
    if (!CFG.crossOriginIframes || !f || f.hasAttribute("sandbox")) return;
    try {{
      const src = f.getAttribute("src") || "";
      if (!src) return;
      const u = new URL(src, location.href);
      if (u.origin !== location.origin) {{
        f.setAttribute("sandbox", "allow-scripts allow-same-origin allow-forms allow-presentation allow-popups-to-escape-sandbox");
      }}
    }} catch (_) {{}}
  }}
  if (CFG.crossOriginIframes || CFG.enforceNoopener) {{
    const scanNode = function(node) {{
      if (!node || node.nodeType !== 1) return;
      if (CFG.enforceNoopener) {{
        if (node.tagName === "A") hardenAnchor(node);
        if (node.querySelectorAll) node.querySelectorAll('a[target="_blank"]').forEach(hardenAnchor);
      }}
      if (CFG.crossOriginIframes) {{
        if (node.tagName === "IFRAME") hardenIframe(node);
        if (node.querySelectorAll) node.querySelectorAll("iframe[src]").forEach(hardenIframe);
      }}
    }};
    const startObs = function() {{
      scanNode(document.documentElement);
      try {{
        const mo = new MutationObserver(function(muts) {{
          for (let i = 0; i < muts.length; i++) {{
            const added = muts[i].addedNodes;
            for (let j = 0; j < added.length; j++) scanNode(added[j]);
          }}
        }});
        mo.observe(document.documentElement, {{ childList: true, subtree: true }});
      }} catch (_) {{}}
    }};
    if (document.documentElement) startObs();
    else document.addEventListener("DOMContentLoaded", startObs, {{ once: true }});
  }}
}})();"#,
        )
    }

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

    #[test]
    fn upgrades_public_http_and_builds_security_defense_script() {
        assert_eq!(
            ShieldEngine::upgrade_to_https_if_enabled("http://example.com/page", true),
            "https://example.com/page"
        );
        assert_eq!(
            ShieldEngine::upgrade_to_https_if_enabled("http://127.0.0.1:8080/app", true),
            "http://127.0.0.1:8080/app"
        );
        assert_eq!(
            ShieldEngine::upgrade_to_https_if_enabled("http://localhost:3000/", true),
            "http://localhost:3000/"
        );
        assert_eq!(
            ShieldEngine::upgrade_to_https_if_enabled("http://example.com/", false),
            "http://example.com/"
        );

        let mut cfg = SecurityDefenseConfig::default();
        cfg.abusive_sites.push("bad-overlay.example".to_string());
        let js = ShieldEngine::build_security_defense_script(&cfg);
        assert!(js.contains("transient-activation"));
        assert!(js.contains("invisible-overlay"));
        assert!(js.contains("abusive-site"));
        assert!(js.contains("bad-overlay.example"));
        assert!(js.contains("noopener"));
        assert!(js.contains("sandbox"));

        cfg.level = 0;
        assert!(ShieldEngine::build_security_defense_script(&cfg).is_empty());
    }
}

