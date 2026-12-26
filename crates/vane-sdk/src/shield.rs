//! **VaneShield** (`VaneSDK v0.5.0`) — From-scratch pure-Rust Ad, Tracker & Popup Blocker.
//!
//! Uses a reversed-domain `O(labels)` trie (`com -> doubleclick -> ...`) with zero regex
//! overhead, categorized rule buckets (`Ads`, `Trackers`, `Popups`, `Custom`), per-site
//! protection modes (`Off`, `Basic`, `Moderate`, `Strict`), EasyList-style custom filter
//! parsing (`||domain^`, `@@||allow^`, plain hosts), cosmetic CSS generation, and strict-mode
//! URL tracking-parameter stripping.

use std::collections::{BTreeMap, HashMap};

use url::Url;

use crate::plugin::{VaneCapability, VaneModule, VaneModuleInfo, VANE_SDK_VERSION};

/// Per-site or global protection aggressiveness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShieldMode {
    Off = 0,
    Basic = 1,
    #[default]
    Moderate = 2,
    Strict = 3,
}

impl ShieldMode {
    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => Self::Off,
            1 => Self::Basic,
            3 => Self::Strict,
            _ => Self::Moderate,
        }
    }

    pub fn as_u8(self) -> u8 {
        self as u8
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Basic => "Basic",
            Self::Moderate => "Moderate",
            Self::Strict => "Strict",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Off => "No blocking on this site (allowlisted)",
            Self::Basic => "Blocks intrusive ads, popups & custom rules",
            Self::Moderate => "Blocks ads, trackers, analytics & common ad slots",
            Self::Strict => "Aggressive telemetry blocking, URL parameter strip & full cosmetics",
        }
    }
}

/// Classification bucket displayed on `vane://shield` and the toolbar Shield popover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShieldCategory {
    Ads,
    Trackers,
    Popups,
    Custom,
}

impl ShieldCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ads => "Ad",
            Self::Trackers => "Tracker",
            Self::Popups => "Popup",
            Self::Custom => "Custom",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Ads => "ads",
            Self::Trackers => "trackers",
            Self::Popups => "popups",
            Self::Custom => "custom",
        }
    }

    pub fn stat_index(self) -> usize {
        match self {
            Self::Ads => 0,
            Self::Trackers => 1,
            Self::Popups => 2,
            Self::Custom => 3,
        }
    }
}

/// Result returned when `VaneShieldEngine` blocks a network request or popup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShieldDecision {
    pub blocked: bool,
    pub category: ShieldCategory,
    pub rule: String,
    pub matched_host: String,
}

/// Compact per-site counter bucket `[ads, trackers, popups, custom]`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SiteShieldStats {
    pub ads: u32,
    pub trackers: u32,
    pub popups: u32,
    pub custom: u32,
}

impl SiteShieldStats {
    pub fn total(self) -> u32 {
        self.ads + self.trackers + self.popups + self.custom
    }

    pub fn from_arr(a: [u32; 4]) -> Self {
        Self {
            ads: a[0],
            trackers: a[1],
            popups: a[2],
            custom: a[3],
        }
    }

    pub fn to_arr(self) -> [u32; 4] {
        [self.ads, self.trackers, self.popups, self.custom]
    }
}

// -----------------------------------------------------------------------------
// Built-in Curated Blocklists (pure-Rust, zero external dependency)
// -----------------------------------------------------------------------------

pub const BUILTIN_AD_DOMAINS: &[&str] = &[
    "doubleclick.net",
    "googlesyndication.com",
    "googleadservices.com",
    "googleads.g.doubleclick.net",
    "pubads.g.doubleclick.net",
    "static.doubleclick.net",
    "ad.doubleclick.net",
    "s0.2mdn.net",
    "imasdk.googleapis.com",
    "ads.google.com",
    "adservice.google.com",
    "ads.youtube.com",
    "pagead2.googlesyndication.com",
    "tpc.googlesyndication.com",
    "taboola.com",
    "outbrain.com",
    "criteo.com",
    "criteo.net",
    "amazon-adsystem.com",
    "pubmatic.com",
    "appnexus.com",
    "adnxs.com",
    "rubiconproject.com",
    "openx.net",
    "casalemedia.com",
    "media.net",
    "adroll.com",
    "moatads.com",
    "advertising.com",
    "adform.net",
    "bidswitch.net",
    "smartadserver.com",
    "yieldmo.com",
    "sharethrough.com",
    "triplelift.com",
    "indexexchange.com",
    "sovrn.com",
    "contextweb.com",
    "revcontent.com",
    "mgid.com",
    "zedo.com",
    "serving-sys.com",
    "flashtalking.com",
    "teads.tv",
    "spotxchange.com",
    "adsafeprotected.com",
    "doubleverify.com",
];

pub const BUILTIN_TRACKER_DOMAINS: &[&str] = &[
    "google-analytics.com",
    "googletagmanager.com",
    "connect.facebook.net",
    "pixel.facebook.com",
    "ads.twitter.com",
    "ads-api.twitter.com",
    "analytics.twitter.com",
    "analytics.tiktok.com",
    "hotjar.com",
    "hotjar.io",
    "mixpanel.com",
    "segment.io",
    "segment.com",
    "fullstory.com",
    "clarity.ms",
    "amplitude.com",
    "heap.io",
    "heapanalytics.com",
    "scorecardresearch.com",
    "quantserve.com",
    "demdex.net",
    "omtrdc.net",
    "krxd.net",
    "bluekai.com",
    "tapad.com",
    "branch.io",
    "appsflyer.com",
    "adjust.com",
    "newrelic.com",
    "nr-data.net",
    "datadoghq.com",
    "sentry.io",
    "bugsnag.com",
    "logrocket.com",
    "mouseflow.com",
    "crazyegg.com",
    "onesignal.com",
];

pub const BUILTIN_POPUP_DOMAINS: &[&str] = &[
    "popads.net",
    "popcash.net",
    "propellerads.com",
    "adsterra.com",
    "exoclick.com",
    "juicyads.com",
    "clickadu.com",
    "hilltopads.com",
    "monetag.com",
    "admaven.com",
    "trafficjunky.com",
    "onclickalgo.com",
    "betterbanners.org",
    "adskeeper.com",
    "zeroredirect.com",
    "realsrv.com",
    "tsyndicate.com",
    "onclasrv.com",
    "pushwoosh.com",
    "pushnami.com",
    "shorte.st",
    "adf.ly",
];

const BASIC_AD_PATHS: &[&str] = &[
    "/pagead/",
    "/adserver",
    "/ads.js",
    "/api/stats/ads",
    "/get_midroll_info",
    "/api/stats/atr",
    "/pagead/adview",
    "/pagead/interaction",
    "/pcs/activeview",
    "/youtubei/v1/log_event",
];
const YOUTUBE_COSMETIC_SELECTORS: &[&str] = &[
    "ytd-ad-slot-renderer",
    "ytd-in-feed-ad-layout-renderer",
    "ytd-banner-promo-renderer",
    "ytd-statement-banner-renderer",
    "ytd-promoted-sparkles-web-renderer",
    "ytd-promoted-sparkles-text-search-renderer",
    "ytd-display-ad-renderer",
    "ytd-companion-slot-renderer",
    "ytd-action-companion-ad-renderer",
    "ytd-player-legacy-desktop-watch-ads-renderer",
    "#masthead-ad",
    "#player-ads",
    ".ytp-ad-module",
    ".ytp-ad-overlay-container",
    ".ytp-ad-text-overlay",
    ".ytp-ad-player-overlay",
    ".ytp-ad-player-overlay-layout",
    "ytd-engagement-panel-section-list-renderer[target-id=\"engagement-panel-ads\"]",
    "ytd-rich-item-renderer:has(ytd-ad-slot-renderer)",
    "ytd-enforcement-message-view-model",
    "tp-yt-paper-dialog:has(ytd-enforcement-message-view-model)",
];
const MODERATE_TRACKER_PATHS: &[&str] = &["/gtag/js", "/ptracking", "/log_event?"];
const STRICT_TELEMETRY_PATHS: &[&str] = &[
    "/collect?",
    "/beacon",
    "/telemetry",
    "/pixel?",
    "/metrics?",
    "/analytics.js",
    "/events/track",
];
const POPUP_PATTERNS: &[&str] = &[
    "/popunder",
    "/clickunder",
    "/aclk",
    "/adclick",
    "/pagead/",
    "utm_source=pop",
    "ad_type=pop",
];
const TRACKING_QUERY_PARAMS: &[&str] = &[
    "utm_source",
    "utm_medium",
    "utm_campaign",
    "utm_term",
    "utm_content",
    "fbclid",
    "gclid",
    "mc_eid",
    "yclid",
    "msclkid",
    "igshid",
];
const BUILTIN_COSMETIC_SELECTORS: &[&str] = &[
    "ins.adsbygoogle",
    "[data-ad-slot]",
    "[data-google-query-id]",
    ".ad-banner",
    ".ad-container",
    ".advertisement",
    "ytd-ad-slot-renderer",
    "ytd-display-ad-renderer",
    "ytd-promoted-sparkles-web-renderer",
    "#masthead-ad",
    "#player-ads",
    ".taboola-widget",
    ".OUTBRAIN",
];

// -----------------------------------------------------------------------------
// Fast Reversed-Domain Trie (O(labels))
// -----------------------------------------------------------------------------

#[derive(Default, Debug, Clone)]
struct TrieNode {
    terminal: bool,
    children: HashMap<String, TrieNode>,
}

/// Pure-Rust `O(labels)` reversed-domain matching trie supporting exact & subdomain matches.
#[derive(Default, Debug, Clone)]
pub struct VShieldTrie {
    root: TrieNode,
    count: usize,
}

impl VShieldTrie {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, raw_domain: &str) {
        let domain = normalize_domain(raw_domain);
        if domain.is_empty() {
            return;
        }
        let mut node = &mut self.root;
        for label in domain.rsplit('.') {
            node = node.children.entry(label.to_string()).or_default();
        }
        if !node.terminal {
            node.terminal = true;
            self.count += 1;
        }
    }

    /// Returns the matched rule domain (e.g. `"doubleclick.net"` for `"ad.doubleclick.net"`).
    pub fn match_domain(&self, raw_host: &str) -> Option<String> {
        let host = normalize_domain(raw_host);
        if host.is_empty() {
            return None;
        }
        let mut node = &self.root;
        let mut matched: Vec<&str> = Vec::new();
        let mut best: Option<String> = None;
        for label in host.rsplit('.') {
            match node.children.get(label) {
                Some(next) => {
                    matched.push(label);
                    node = next;
                    if node.terminal {
                        best = Some(matched.iter().rev().copied().collect::<Vec<_>>().join("."));
                    }
                }
                None => break,
            }
        }
        best
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
}

fn normalize_domain(raw: &str) -> String {
    let mut s = raw.trim().to_ascii_lowercase();
    if let Some(rest) = s.strip_prefix("||") {
        s = rest.to_string();
    }
    if let Some(rest) = s.strip_prefix("*.") {
        s = rest.to_string();
    }
    if let Some(pos) = s.find('^') {
        s.truncate(pos);
    }
    if let Some(pos) = s.find('/') {
        s.truncate(pos);
    }
    let trimmed = s.trim_matches('.').trim();
    if trimmed.is_empty()
        || trimmed.contains(' ')
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_')
    {
        return String::new();
    }
    trimmed.strip_prefix("www.").unwrap_or(trimmed).to_string()
}

fn extract_clean_host(raw_url: &str) -> Option<String> {
    let parsed = Url::parse(raw_url.trim()).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    Some(host.strip_prefix("www.").unwrap_or(&host).to_string())
}

// -----------------------------------------------------------------------------
// First-Party VaneShieldEngine
// -----------------------------------------------------------------------------

pub struct VaneShieldEngine {
    pub global_enabled: bool,
    pub default_mode: ShieldMode,
    site_modes: BTreeMap<String, ShieldMode>,
    allow_trie: VShieldTrie,
    ads_trie: VShieldTrie,
    trackers_trie: VShieldTrie,
    popups_trie: VShieldTrie,
    custom_block_trie: VShieldTrie,
    cosmetic_rules: BTreeMap<String, Vec<String>>,
    custom_rules_raw: Vec<String>,
}

impl Default for VaneShieldEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl VaneShieldEngine {
    pub fn new() -> Self {
        let mut ads_trie = VShieldTrie::new();
        for d in BUILTIN_AD_DOMAINS {
            ads_trie.insert(d);
        }
        let mut trackers_trie = VShieldTrie::new();
        for d in BUILTIN_TRACKER_DOMAINS {
            trackers_trie.insert(d);
        }
        let mut popups_trie = VShieldTrie::new();
        for d in BUILTIN_POPUP_DOMAINS {
            popups_trie.insert(d);
        }
        Self {
            global_enabled: true,
            default_mode: ShieldMode::Moderate,
            site_modes: BTreeMap::new(),
            allow_trie: VShieldTrie::new(),
            ads_trie,
            trackers_trie,
            popups_trie,
            custom_block_trie: VShieldTrie::new(),
            cosmetic_rules: BTreeMap::new(),
            custom_rules_raw: Vec::new(),
        }
    }

    /// Rebuilds dynamic rules & per-site overrides cleanly from persisted browser state.
    pub fn rebuild_from_config(
        &mut self,
        global_enabled: bool,
        default_mode_u8: u8,
        site_modes: &BTreeMap<String, u8>,
        custom_blocked_hosts: &[String],
        custom_rules: &[String],
        cosmetic_rules: &BTreeMap<String, Vec<String>>,
    ) {
        self.global_enabled = global_enabled;
        self.default_mode = ShieldMode::from_u8(default_mode_u8);
        self.site_modes = site_modes
            .iter()
            .map(|(k, &v)| (normalize_domain(k), ShieldMode::from_u8(v)))
            .filter(|(k, _)| !k.is_empty())
            .collect();
        self.allow_trie = VShieldTrie::new();
        self.custom_block_trie = VShieldTrie::new();
        self.custom_rules_raw = custom_rules.to_vec();

        for h in custom_blocked_hosts {
            self.custom_block_trie.insert(h);
        }
        for rule in custom_rules {
            let trimmed = rule.trim();
            if trimmed.is_empty() || trimmed.starts_with('!') || trimmed.starts_with('#') {
                continue;
            }
            if let Some(allow_rest) = trimmed.strip_prefix("@@") {
                self.allow_trie.insert(allow_rest);
            } else {
                self.custom_block_trie.insert(trimmed);
            }
        }
        self.cosmetic_rules = cosmetic_rules
            .iter()
            .map(|(k, v)| (normalize_domain(k), v.clone()))
            .filter(|(k, v)| !k.is_empty() && !v.is_empty())
            .collect();
    }

    pub fn effective_mode_for_site(&self, site_host: &str) -> ShieldMode {
        if !self.global_enabled {
            return ShieldMode::Off;
        }
        let norm = normalize_domain(site_host);
        if let Some(&mode) = self.site_modes.get(&norm) {
            return mode;
        }
        self.default_mode
    }

    pub fn rule_counts(&self) -> (usize, usize, usize, usize, usize) {
        (
            self.ads_trie.len(),
            self.trackers_trie.len(),
            self.popups_trie.len(),
            self.custom_block_trie.len(),
            self.allow_trie.len(),
        )
    }

    pub fn custom_rules(&self) -> &[String] {
        &self.custom_rules_raw
    }

    /// Evaluates a subresource or navigation request against `VaneShieldEngine`.
    pub fn evaluate_request(&self, req_url: &str, page_url: &str) -> Option<ShieldDecision> {
        if !self.global_enabled {
            return None;
        }
        let lower = req_url.trim().to_ascii_lowercase();
        if lower.is_empty()
            || lower.starts_with("data:")
            || lower.starts_with("blob:")
            || lower.starts_with("chrome-extension:")
            || lower.starts_with("chrome-devtools:")
            || lower.starts_with("devtools:")
            || lower.starts_with("vane:")
        {
            return None;
        }
        let site_host = extract_clean_host(page_url).unwrap_or_default();
        let mode = self.effective_mode_for_site(&site_host);
        if mode == ShieldMode::Off {
            return None;
        }
        let req_host = extract_clean_host(&lower).unwrap_or_default();
        // Custom allowlist (`@@||domain^`) always takes highest priority.
        if !req_host.is_empty() && self.allow_trie.match_domain(&req_host).is_some() {
            return None;
        }
        // Custom block rules apply in Basic, Moderate, and Strict.
        if let Some(rule) = self.custom_block_trie.match_domain(&req_host) {
            return Some(ShieldDecision {
                blocked: true,
                category: ShieldCategory::Custom,
                rule,
                matched_host: req_host,
            });
        }
        if let Some(rule) = self.ads_trie.match_domain(&req_host) {
            return Some(ShieldDecision {
                blocked: true,
                category: ShieldCategory::Ads,
                rule,
                matched_host: req_host,
            });
        }
        if let Some(rule) = self.popups_trie.match_domain(&req_host) {
            return Some(ShieldDecision {
                blocked: true,
                category: ShieldCategory::Popups,
                rule,
                matched_host: req_host,
            });
        }
        if let Ok(parsed) = Url::parse(&lower) {
            let path_q = match parsed.query() {
                Some(q) => format!("{}?{q}", parsed.path()),
                None => parsed.path().to_string(),
            };
            for pat in BASIC_AD_PATHS {
                if path_q.contains(pat) {
                    return Some(ShieldDecision {
                        blocked: true,
                        category: ShieldCategory::Ads,
                        rule: (*pat).to_string(),
                        matched_host: req_host,
                    });
                }
            }
            if mode.as_u8() >= ShieldMode::Moderate.as_u8() {
                if let Some(rule) = self.trackers_trie.match_domain(&req_host) {
                    return Some(ShieldDecision {
                        blocked: true,
                        category: ShieldCategory::Trackers,
                        rule,
                        matched_host: req_host,
                    });
                }
                for pat in MODERATE_TRACKER_PATHS {
                    if path_q.contains(pat) {
                        return Some(ShieldDecision {
                            blocked: true,
                            category: ShieldCategory::Trackers,
                            rule: (*pat).to_string(),
                            matched_host: req_host,
                        });
                    }
                }
            }
            if mode == ShieldMode::Strict {
                for pat in STRICT_TELEMETRY_PATHS {
                    if path_q.contains(pat) {
                        return Some(ShieldDecision {
                            blocked: true,
                            category: ShieldCategory::Trackers,
                            rule: (*pat).to_string(),
                            matched_host: req_host,
                        });
                    }
                }
            }
        }
        None
    }

    /// Evaluates a popup window request before Chromium opens a new tab/window.
    pub fn evaluate_popup(&self, popup_url: &str, opener_url: &str) -> Option<ShieldDecision> {
        let site_host = extract_clean_host(opener_url).unwrap_or_default();
        let mode = self.effective_mode_for_site(&site_host);
        if mode == ShieldMode::Off {
            return None;
        }
        let lower = popup_url.trim().to_ascii_lowercase();
        if lower.is_empty() {
            return None;
        }
        if lower.starts_with("javascript:") {
            return Some(ShieldDecision {
                blocked: true,
                category: ShieldCategory::Popups,
                rule: "script-popup".to_string(),
                matched_host: site_host,
            });
        }
        let host = extract_clean_host(&lower).unwrap_or_default();
        if !host.is_empty() && self.allow_trie.match_domain(&host).is_some() {
            return None;
        }
        if let Some(rule) = self.popups_trie.match_domain(&host) {
            return Some(ShieldDecision {
                blocked: true,
                category: ShieldCategory::Popups,
                rule,
                matched_host: host,
            });
        }
        if let Some(rule) = self.ads_trie.match_domain(&host) {
            return Some(ShieldDecision {
                blocked: true,
                category: ShieldCategory::Popups,
                rule,
                matched_host: host,
            });
        }
        if let Some(rule) = self.custom_block_trie.match_domain(&host) {
            return Some(ShieldDecision {
                blocked: true,
                category: ShieldCategory::Custom,
                rule,
                matched_host: host,
            });
        }
        for pat in POPUP_PATTERNS {
            if lower.contains(pat) {
                return Some(ShieldDecision {
                    blocked: true,
                    category: ShieldCategory::Popups,
                    rule: (*pat).to_string(),
                    matched_host: host,
                });
            }
        }
        None
    }

    /// Strips tracking query parameters (`utm_*`, `fbclid`, `gclid`, etc.) in `Strict` mode.
    pub fn strip_tracking_params(&self, raw_url: &str, page_url: &str) -> Option<String> {
        let site_host = extract_clean_host(page_url)
            .or_else(|| extract_clean_host(raw_url))
            .unwrap_or_default();
        if self.effective_mode_for_site(&site_host) != ShieldMode::Strict {
            return None;
        }
        let mut parsed = Url::parse(raw_url.trim()).ok()?;
        let original: Vec<(String, String)> = parsed
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        if original.is_empty() {
            return None;
        }
        let kept: Vec<(String, String)> = original
            .iter()
            .filter(|(k, _)| {
                let kl = k.to_ascii_lowercase();
                !TRACKING_QUERY_PARAMS.iter().any(|p| kl == *p)
            })
            .cloned()
            .collect();
        if kept.len() == original.len() {
            return None;
        }
        if kept.is_empty() {
            parsed.set_query(None);
        } else {
            let mut qp = parsed.query_pairs_mut();
            qp.clear();
            for (k, v) in kept {
                qp.append_pair(&k, &v);
            }
        }
        Some(parsed.to_string())
    }

    /// Builds combined cosmetic CSS rules to hide empty ad slots & user-picked elements.
    pub fn cosmetic_css_for_site(&self, site_host: &str) -> Option<String> {
        let mode = self.effective_mode_for_site(site_host);
        if mode == ShieldMode::Off {
            return None;
        }
        let norm = normalize_domain(site_host);
        let mut selectors: Vec<&str> = Vec::new();
        if mode.as_u8() >= ShieldMode::Moderate.as_u8() {
            selectors.extend_from_slice(BUILTIN_COSMETIC_SELECTORS);
        }
        if is_youtube_host(&norm) && mode.as_u8() >= ShieldMode::Basic.as_u8() {
            for sel in YOUTUBE_COSMETIC_SELECTORS {
                if !selectors.contains(sel) {
                    selectors.push(sel);
                }
            }
        }
        if let Some(custom) = self.cosmetic_rules.get(&norm) {
            for sel in custom {
                let t = sel.trim();
                if !t.is_empty() {
                    selectors.push(t);
                }
            }
        }
        if selectors.is_empty() {
            return None;
        }
        let mut css = selectors.join(", ");
        css.push_str(" { display: none !important; visibility: hidden !important; }");
        Some(css)
    }

    /// Generates the idempotent 3-layer YouTube ad-pruning, skip & anti-adblock defense script.
    ///
    /// Returns `None` if global Shield is off, the site is allowlisted (`Off`), or `site_host`
    /// is not `youtube.com` / `*.youtube.com`.
    pub fn youtube_adblock_js(&self, site_host: &str) -> Option<String> {
        if !self.global_enabled {
            return None;
        }
        let norm = normalize_domain(site_host);
        if !is_youtube_host(&norm) {
            return None;
        }
        if self.effective_mode_for_site(&norm) == ShieldMode::Off {
            return None;
        }
        Some(YOUTUBE_ADBLOCK_JS.to_string())
    }

    /// Builds an origin-guarded YouTube 3-layer ad-blocking + cosmetic CSS init script
    /// for WebView2 (`with_initialization_script_for_main_only`), forwarding live block
    /// events through `window.ipc.postMessage("vane_blocked:youtube:" + reason)`.
    pub fn youtube_adblock_init_script_for_webview() -> String {
        let mut css = YOUTUBE_COSMETIC_SELECTORS.join(", ");
        css.push_str(" { display: none !important; visibility: hidden !important; }");
        let css_json = serde_json::to_string(&css).unwrap_or_else(|_| "\"\"".to_string());
        let yt_js = YOUTUBE_ADBLOCK_JS.replace(
            "console.log(\"__VANE_SHIELD_YT__:\" + reason);",
            "if (window.ipc && window.ipc.postMessage) { window.ipc.postMessage(\"vane_blocked:youtube:\" + reason); } else { console.log(\"__VANE_SHIELD_YT__:\" + reason); }",
        );
        format!(
            r#"(function(){{
  if (!/(^|\.)youtube\.com$/i.test(location.hostname)) return;
  try {{
    var s = document.getElementById("__vane_yt_cosmetics__");
    if (!s) {{
      s = document.createElement("style");
      s.id = "__vane_yt_cosmetics__";
      s.textContent = {css_json};
      (document.head || document.documentElement).appendChild(s);
    }}
  }} catch (_) {{}}
  {yt_js}
}})();"#,
        )
    }
}

fn is_youtube_host(norm_host: &str) -> bool {
    norm_host == "youtube.com" || norm_host.ends_with(".youtube.com")
}

const YOUTUBE_ADBLOCK_JS: &str = r#"(function(){
  if (window.__vaneYtShieldV2) return;
  window.__vaneYtShieldV2 = true;

  var AD_KEYS = [
    "adPlacements",
    "playerAds",
    "adSlots",
    "adBreakHeartbeatParams",
    "adBreaks",
    "enforcementMessageViewModel"
  ];
  var AD_RENDERERS = [
    "adSlotRenderer",
    "promotedSparklesWebRenderer",
    "promotedSparklesTextSearchRenderer",
    "displayAdRenderer",
    "bannerPromoRenderer",
    "statementBannerRenderer",
    "mealbarPromoRenderer",
    "inFeedAdLayoutRenderer",
    "actionCompanionAdRenderer"
  ];

  var lastLogAt = {};
  function reportBlock(reason) {
    try {
      var now = Date.now();
      if (!lastLogAt[reason] || now - lastLogAt[reason] > 1800) {
        lastLogAt[reason] = now;
        console.log("__VANE_SHIELD_YT__:" + reason);
      }
    } catch (_) {}
  }

  function isAdItem(item) {
    if (!item || typeof item !== "object") return false;
    for (var i = 0; i < AD_RENDERERS.length; i++) {
      if (Object.prototype.hasOwnProperty.call(item, AD_RENDERERS[i])) return true;
    }
    try {
      var rich = item.richItemRenderer && item.richItemRenderer.content;
      if (rich && Object.prototype.hasOwnProperty.call(rich, "adSlotRenderer")) return true;
    } catch (_) {}
    return false;
  }

  function pruneYtAds(obj, depth) {
    if (!obj || typeof obj !== "object" || (depth || 0) > 16) return obj;
    var d = (depth || 0) + 1;
    var pruned = false;
    if (Array.isArray(obj)) {
      for (var i = obj.length - 1; i >= 0; i--) {
        if (isAdItem(obj[i])) {
          obj.splice(i, 1);
          pruned = true;
        } else {
          pruneYtAds(obj[i], d);
        }
      }
      if (pruned) reportBlock("feed-ad-pruned");
      return obj;
    }
    for (var k = 0; k < AD_KEYS.length; k++) {
      var key = AD_KEYS[k];
      if (Object.prototype.hasOwnProperty.call(obj, key)) {
        if (Array.isArray(obj[key])) {
          if (obj[key].length > 0) pruned = true;
          obj[key] = [];
        } else {
          if (obj[key]) pruned = true;
          delete obj[key];
        }
      }
    }
    if (pruned) reportBlock("player-ad-pruned");
    var keys = Object.keys(obj);
    for (var j = 0; j < keys.length; j++) {
      var ck = keys[j];
      if (ck === "responseContext" || ck === "videoDetails" || ck === "streamingData") continue;
      var val = obj[ck];
      if (val && typeof val === "object") {
        pruneYtAds(val, d);
      }
    }
    return obj;
  }

  function installGlobalTrap(prop) {
    try {
      var stored = window[prop];
      if (stored && typeof stored === "object") {
        try { pruneYtAds(stored, 0); } catch (_) {}
      }
      Object.defineProperty(window, prop, {
        configurable: true,
        enumerable: true,
        get: function() { return stored; },
        set: function(v) {
          try { if (v && typeof v === "object") pruneYtAds(v, 0); } catch (_) {}
          stored = v;
        }
      });
    } catch (_) {}
  }
  installGlobalTrap("ytInitialPlayerResponse");
  installGlobalTrap("ytInitialData");

  // Wrap JSON.parse for YouTube player/feed responses
  try {
    var origParse = JSON.parse;
    JSON.parse = function(text, reviver) {
      var res = origParse.call(this, text, reviver);
      try {
        if (res && typeof res === "object" && (
          Object.prototype.hasOwnProperty.call(res, "adPlacements") ||
          Object.prototype.hasOwnProperty.call(res, "playerAds") ||
          Object.prototype.hasOwnProperty.call(res, "adSlots") ||
          Object.prototype.hasOwnProperty.call(res, "onResponseReceivedActions") ||
          Object.prototype.hasOwnProperty.call(res, "onResponseReceivedEndpoints")
        )) {
          pruneYtAds(res, 0);
        }
      } catch (_) {}
      return res;
    };
  } catch (_) {}

  // Wrap Response.prototype.json & .text for /youtubei/v1/
  try {
    var origJson = Response.prototype.json;
    Response.prototype.json = function() {
      var url = this.url || "";
      return origJson.call(this).then(function(data) {
        try {
          if (url.indexOf("/youtubei/v1/") !== -1 || (data && (data.adPlacements || data.playerAds || data.adSlots))) {
            pruneYtAds(data, 0);
          }
        } catch (_) {}
        return data;
      });
    };
  } catch (_) {}

  try {
    var origText = Response.prototype.text;
    Response.prototype.text = function() {
      var url = this.url || "";
      return origText.call(this).then(function(txt) {
        try {
          if (url.indexOf("/youtubei/v1/") !== -1 && txt && (
            txt.indexOf("adPlacements") !== -1 ||
            txt.indexOf("playerAds") !== -1 ||
            txt.indexOf("adSlots") !== -1 ||
            txt.indexOf("adSlotRenderer") !== -1
          )) {
            var parsed = JSON.parse(txt);
            pruneYtAds(parsed, 0);
            return JSON.stringify(parsed);
          }
        } catch (_) {}
        return txt;
      });
    };
  } catch (_) {}

  // Wrap XMLHttpRequest open + responseText for /youtubei/v1/
  try {
    var origOpen = XMLHttpRequest.prototype.open;
    XMLHttpRequest.prototype.open = function(method, url) {
      try { this._vaneUrl = typeof url === "string" ? url : String(url || ""); } catch (_) {}
      return origOpen.apply(this, arguments);
    };
    var rtDesc = Object.getOwnPropertyDescriptor(XMLHttpRequest.prototype, "responseText");
    if (rtDesc && typeof rtDesc.get === "function") {
      Object.defineProperty(XMLHttpRequest.prototype, "responseText", {
        configurable: true,
        enumerable: rtDesc.enumerable,
        get: function() {
          var raw = rtDesc.get.call(this);
          try {
            if (this._vaneUrl && this._vaneUrl.indexOf("/youtubei/v1/") !== -1 && raw && (
              raw.indexOf("adPlacements") !== -1 ||
              raw.indexOf("playerAds") !== -1 ||
              raw.indexOf("adSlots") !== -1
            )) {
              var parsed = JSON.parse(raw);
              pruneYtAds(parsed, 0);
              return JSON.stringify(parsed);
            }
          } catch (_) {}
          return raw;
        }
      });
    }
  } catch (_) {}

  // Player ad-skip, mute/fast-forward, and anti-adblock popup removal
  var wasAdShowing = false;
  var savedMuted = false;

  function sweepYouTubeAds() {
    try {
      // Remove anti-adblock enforcement modals and resume if paused
      var dialogs = document.querySelectorAll("tp-yt-paper-dialog, ytd-enforcement-message-view-model");
      for (var d = 0; d < dialogs.length; d++) {
        var el = dialogs[d];
        if (el.tagName === "YTD-ENFORCEMENT-MESSAGE-VIEW-MODEL" || el.querySelector("ytd-enforcement-message-view-model")) {
          el.remove();
          var rv = document.querySelector("video.html5-main-video");
          if (rv && rv.paused) {
            try { rv.play().catch(function(){}); } catch (_) {}
          }
          reportBlock("anti-adblock-dismissed");
        }
      }

      var closeBtns = document.querySelectorAll(".ytp-ad-overlay-close-button");
      for (var c = 0; c < closeBtns.length; c++) {
        try { closeBtns[c].click(); } catch (_) {}
      }

      var skipBtns = document.querySelectorAll(".ytp-ad-skip-button, .ytp-ad-skip-button-modern, .ytp-skip-ad-button");
      for (var s = 0; s < skipBtns.length; s++) {
        try {
          skipBtns[s].click();
          reportBlock("video-ad-skipped");
        } catch (_) {}
      }

      var player = document.getElementById("movie_player");
      var video = document.querySelector("video.html5-main-video") || document.querySelector("video");
      var adActive = !!(player && (player.classList.contains("ad-showing") || player.classList.contains("ad-interrupting")));
      if (adActive && video) {
        if (!wasAdShowing) {
          savedMuted = !!video.muted;
          wasAdShowing = true;
          reportBlock("video-ad-fast-forwarded");
        }
        video.muted = true;
        try { video.playbackRate = 16; } catch (_) {}
        if (isFinite(video.duration) && video.duration > 0.1) {
          try { video.currentTime = Math.max(0, video.duration - 0.05); } catch (_) {}
        }
      } else if (wasAdShowing && video) {
        wasAdShowing = false;
        video.muted = savedMuted;
        try { video.playbackRate = 1; } catch (_) {}
      }
    } catch (_) {}
  }

  try {
    var obs = new MutationObserver(sweepYouTubeAds);
    var startObs = function() {
      var root = document.documentElement || document.body;
      if (root) obs.observe(root, { childList: true, subtree: true, attributes: true, attributeFilter: ["class"] });
    };
    startObs();
    if (!document.documentElement) document.addEventListener("DOMContentLoaded", startObs, { once: true });
  } catch (_) {}
  setInterval(sweepYouTubeAds, 200);
})();"#;

impl VaneModule for VaneShieldEngine {
    fn info(&self) -> VaneModuleInfo {
        VaneModuleInfo {
            id: "vshield",
            name: "Vane Shield",
            version: VANE_SDK_VERSION,
            capabilities: &[VaneCapability::Shield],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trie_matches_exact_and_subdomains() {
        let mut trie = VShieldTrie::new();
        trie.insert("||doubleclick.net^");
        assert_eq!(trie.match_domain("doubleclick.net").as_deref(), Some("doubleclick.net"));
        assert_eq!(
            trie.match_domain("stats.g.doubleclick.net").as_deref(),
            Some("doubleclick.net")
        );
        assert_eq!(trie.match_domain("notdoubleclick.net"), None);
    }

    #[test]
    fn mode_gating_and_allowlist_precedence() {
        let mut shield = VaneShieldEngine::new();
        // Moderate blocks both ads and trackers
        assert_eq!(
            shield
                .evaluate_request("https://pagead2.googlesyndication.com/ad.js", "https://news.example/")
                .map(|d| d.category),
            Some(ShieldCategory::Ads)
        );
        assert_eq!(
            shield
                .evaluate_request("https://www.google-analytics.com/g/collect", "https://news.example/")
                .map(|d| d.category),
            Some(ShieldCategory::Trackers)
        );

        // Basic blocks ads, allows trackers
        let mut site_modes = BTreeMap::new();
        site_modes.insert("basic.example".to_string(), ShieldMode::Basic.as_u8());
        site_modes.insert("off.example".to_string(), ShieldMode::Off.as_u8());
        site_modes.insert("strict.example".to_string(), ShieldMode::Strict.as_u8());
        let custom_rules = vec![
            "||ads.custom.test^".to_string(),
            "@@||safe.doubleclick.net^".to_string(),
        ];
        shield.rebuild_from_config(true, 2, &site_modes, &[], &custom_rules, &BTreeMap::new());

        assert!(shield
            .evaluate_request("https://pagead2.googlesyndication.com/a", "https://basic.example/")
            .is_some());
        assert!(shield
            .evaluate_request("https://www.google-analytics.com/a", "https://basic.example/")
            .is_none());
        assert!(shield
            .evaluate_request("https://pagead2.googlesyndication.com/a", "https://off.example/")
            .is_none());
        assert!(shield
            .evaluate_request("https://safe.doubleclick.net/ok.js", "https://strict.example/")
            .is_none());
        assert_eq!(
            shield
                .evaluate_request("https://x.ads.custom.test/b", "https://basic.example/")
                .map(|d| d.category),
            Some(ShieldCategory::Custom)
        );
        assert!(shield
            .evaluate_request("https://api.strict.example/telemetry", "https://strict.example/")
            .is_some());
    }

    #[test]
    fn strict_mode_strips_tracking_query_params() {
        let mut shield = VaneShieldEngine::new();
        let mut site_modes = BTreeMap::new();
        site_modes.insert("shop.example".to_string(), ShieldMode::Strict.as_u8());
        shield.rebuild_from_config(true, 2, &site_modes, &[], &[], &BTreeMap::new());

        let cleaned = shield
            .strip_tracking_params(
                "https://shop.example/item?id=42&utm_source=fb&fbclid=abc123",
                "https://shop.example/",
            )
            .expect("expected tracking params stripped");
        assert_eq!(cleaned, "https://shop.example/item?id=42");
        assert!(shield
            .strip_tracking_params(
                "https://other.example/item?utm_source=fb",
                "https://other.example/"
            )
            .is_none());
    }

    #[test]
    fn cosmetic_css_combines_builtin_and_picked_rules() {
        let mut shield = VaneShieldEngine::new();
        let mut cosmetics = BTreeMap::new();
        cosmetics.insert("news.example".to_string(), vec!["#annoying-banner".to_string()]);
        shield.rebuild_from_config(true, 2, &BTreeMap::new(), &[], &[], &cosmetics);

        let css = shield.cosmetic_css_for_site("news.example").unwrap();
        assert!(css.contains("ytd-ad-slot-renderer"));
        assert!(css.contains("#annoying-banner"));
    }

    #[test]
    fn youtube_shield_blocks_ad_endpoints_and_generates_script_and_cosmetics() {
        let mut shield = VaneShieldEngine::new();
        shield.rebuild_from_config(true, 1, &BTreeMap::new(), &[], &[], &BTreeMap::new());

        // Socket-level YouTube ad/beacon endpoints blocked even in Basic mode.
        assert!(shield
            .evaluate_request(
                "https://googleads.g.doubleclick.net/pagead/viewthroughconversion/123/",
                "https://www.youtube.com/watch?v=abc"
            )
            .is_some());
        assert!(shield
            .evaluate_request(
                "https://www.youtube.com/get_midroll_info?v=abc",
                "https://www.youtube.com/watch?v=abc"
            )
            .is_some());
        assert!(shield
            .evaluate_request(
                "https://www.youtube.com/api/stats/atr?ns=yt",
                "https://www.youtube.com/watch?v=abc"
            )
            .is_some());
        assert!(shield
            .evaluate_request(
                "https://www.youtube.com/youtubei/v1/log_event?alt=json",
                "https://www.youtube.com/"
            )
            .is_some());

        // Critical playback & BotGuard endpoints MUST stay allowed.
        assert!(shield
            .evaluate_request(
                "https://jnn-pa.googleapis.com/$rpc/google.internal.waa.v1.Waa/Create",
                "https://www.youtube.com/"
            )
            .is_none());
        assert!(shield
            .evaluate_request(
                "https://www.youtube.com/youtubei/v1/player?prettyPrint=false",
                "https://www.youtube.com/watch?v=abc"
            )
            .is_none());
        assert!(shield
            .evaluate_request(
                "https://rr1---sn-example.googlevideo.com/videoplayback?id=123",
                "https://www.youtube.com/watch?v=abc"
            )
            .is_none());

        // Cosmetic CSS includes YouTube ad & enforcement selectors on youtube.com even in Basic mode.
        let css = shield.cosmetic_css_for_site("www.youtube.com").unwrap();
        assert!(css.contains("ytd-ad-slot-renderer"));
        assert!(css.contains("ytd-enforcement-message-view-model"));
        assert!(css.contains(".ytp-ad-player-overlay-layout"));

        // YouTube adblock JS only fires on youtube.com hosts and disables cleanly when Off.
        let js = shield.youtube_adblock_js("www.youtube.com").unwrap();
        assert!(js.contains("window.__vaneYtShieldV2"));
        assert!(js.contains("pruneYtAds"));
        assert!(js.contains("__VANE_SHIELD_YT__:"));
        assert!(shield.youtube_adblock_js("example.com").is_none());

        let mut off_sites = BTreeMap::new();
        off_sites.insert("youtube.com".to_string(), ShieldMode::Off.as_u8());
        shield.rebuild_from_config(true, 2, &off_sites, &[], &[], &BTreeMap::new());
        assert!(shield.youtube_adblock_js("www.youtube.com").is_none());
    }
}
