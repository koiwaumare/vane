use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

fn default_zoom() -> f64 {
    1.0
}

fn default_sidebar_open() -> bool {
    true
}

fn default_sidebar_width() -> f32 {
    248.0
}

fn default_next_folder_id() -> u64 {
    1
}

fn default_true() -> bool {
    true
}

fn default_split_ratio() -> f32 {
    0.5
}

fn default_next_id() -> u64 {
    1
}

fn default_audio_boost() -> u16 {
    100
}

fn default_ai_panel_width() -> f32 {
    380.0
}

fn default_news_region() -> String {
    "global".to_string()
}

fn default_news_category() -> String {
    "all".to_string()
}

fn default_wallpaper_auto_switch() -> String {
    "off".to_string()
}

fn default_spatial_width() -> u16 {
    100
}

fn default_stage_depth() -> u16 {
    55
}

fn default_surround_mask() -> u8 {
    0x3F
}

fn default_newtab_card_style() -> String {
    "glass".to_string()
}

fn default_settings_icon_style() -> String {
    "soft".to_string()
}

fn default_nt_search_opacity() -> u8 {
    94
}

fn default_nt_search_blur() -> u8 {
    24
}

fn default_nt_card_opacity() -> u8 {
    84
}

fn default_nt_card_blur() -> u8 {
    20
}

fn default_nt_news_opacity() -> u8 {
    88
}

fn default_nt_news_blur() -> u8 {
    18
}

/// Automatic rule-based tab grouping rule (e.g. "Media" -> youtube.com, spotify.com).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AutoGroupRule {
    pub name: String,
    pub domains: Vec<String>,
    pub color: TabGroupColor,
}

pub fn default_auto_group_rules() -> Vec<AutoGroupRule> {
    vec![
        AutoGroupRule {
            name: "Media".to_string(),
            domains: vec![
                "youtube.com",
                "netflix.com",
                "twitch.tv",
                "spotify.com",
                "vimeo.com",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            color: TabGroupColor::Rose,
        },
        AutoGroupRule {
            name: "Dev".to_string(),
            domains: vec![
                "github.com",
                "gitlab.com",
                "stackoverflow.com",
                "docs.rs",
                "crates.io",
                "localhost",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            color: TabGroupColor::Blue,
        },
        AutoGroupRule {
            name: "Social".to_string(),
            domains: vec![
                "x.com",
                "twitter.com",
                "reddit.com",
                "discord.com",
                "whatsapp.com",
                "instagram.com",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            color: TabGroupColor::Violet,
        },
        AutoGroupRule {
            name: "Workspace".to_string(),
            domains: vec![
                "docs.google.com",
                "drive.google.com",
                "notion.so",
                "figma.com",
                "mail.google.com",
            ]
            .into_iter()
            .map(String::from)
            .collect(),
            color: TabGroupColor::Emerald,
        },
    ]
}

fn default_perm_ask() -> String {
    "ask".to_string()
}

fn default_lang() -> String {
    "en-US".to_string()
}

fn default_eq_bands() -> [f32; 10] {
    [0.0; 10]
}

fn default_quick_search_shortcuts() -> Vec<(String, String)> {
    vec![
        (
            "yt".to_string(),
            "https://www.youtube.com/results?search_query={q}".to_string(),
        ),
        (
            "gh".to_string(),
            "https://github.com/search?q={q}".to_string(),
        ),
        (
            "rd".to_string(),
            "https://www.reddit.com/search/?q={q}".to_string(),
        ),
        (
            "wk".to_string(),
            "https://en.wikipedia.org/w/index.php?search={q}".to_string(),
        ),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VEngineBackend {
    #[default]
    WebView2,
    ChromiumCef,
}

impl VEngineBackend {
    pub const ALL: [VEngineBackend; 2] = [VEngineBackend::WebView2, VEngineBackend::ChromiumCef];

    pub fn label(self) -> &'static str {
        match self {
            VEngineBackend::WebView2 => "WebView2 (Chromium)",
            VEngineBackend::ChromiumCef => "Standalone Chromium (CEF)",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            VEngineBackend::WebView2 => "webview2",
            VEngineBackend::ChromiumCef => "cef",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "webview2" | "default" => Some(VEngineBackend::WebView2),
            "cef" | "chromium" | "chromium_cef" => Some(VEngineBackend::ChromiumCef),
            _ => None,
        }
    }
}

/// Phase-1 migration mode for `VaneOS` -> `vEngine` -> `vRenderM`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VEngineRenderMode {
    /// Uses compatibility host for full JS/DRM web apps; `vRenderM Native` on demand per tab.
    #[default]
    HybridMigration,
    /// Uses pure-Rust `vRenderM Native` for standard pages and keeps compatibility host for heavy web apps.
    NativeFirst,
    /// Forces pure-Rust `vRenderM Native` for all web tabs (zero WebView2 host spawned).
    StandaloneVRenderM,
}

impl VEngineRenderMode {
    pub const ALL: [VEngineRenderMode; 3] = [
        VEngineRenderMode::HybridMigration,
        VEngineRenderMode::NativeFirst,
        VEngineRenderMode::StandaloneVRenderM,
    ];

    pub fn label(self) -> &'static str {
        match self {
            VEngineRenderMode::HybridMigration => "vEngine CEF OSR (Recommended)",
            VEngineRenderMode::NativeFirst => "vEngine CEF + DRM Auto",
            VEngineRenderMode::StandaloneVRenderM => "Pure vEngine CEF Only",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            VEngineRenderMode::HybridMigration => "CEF OSR",
            VEngineRenderMode::NativeFirst => "CEF + DRM",
            VEngineRenderMode::StandaloneVRenderM => "Pure CEF",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            VEngineRenderMode::HybridMigration => "hybrid",
            VEngineRenderMode::NativeFirst => "native_first",
            VEngineRenderMode::StandaloneVRenderM => "standalone_vrenderm",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "hybrid" | "hybrid_migration" | "compat" => Some(VEngineRenderMode::HybridMigration),
            "native_first" | "native" => Some(VEngineRenderMode::NativeFirst),
            "standalone_vrenderm" | "standalone" | "pure" | "vrenderm" => {
                Some(VEngineRenderMode::StandaloneVRenderM)
            }
            _ => None,
        }
    }
}

/// Persistent adaptive UI density managed by `vElements`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VElementsDensity {
    #[default]
    Auto,
    Compact,
    Balanced,
    Spacious,
}

impl VElementsDensity {
    pub const ALL: [VElementsDensity; 4] = [
        VElementsDensity::Auto,
        VElementsDensity::Compact,
        VElementsDensity::Balanced,
        VElementsDensity::Spacious,
    ];

    pub fn label(self) -> &'static str {
        match self {
            VElementsDensity::Auto => "Auto",
            VElementsDensity::Compact => "Compact",
            VElementsDensity::Balanced => "Balanced",
            VElementsDensity::Spacious => "Spacious",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            VElementsDensity::Auto => "auto",
            VElementsDensity::Compact => "compact",
            VElementsDensity::Balanced => "balanced",
            VElementsDensity::Spacious => "spacious",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "auto" | "responsive" => Some(VElementsDensity::Auto),
            "compact" => Some(VElementsDensity::Compact),
            "balanced" | "default" => Some(VElementsDensity::Balanced),
            "spacious" | "comfortable" => Some(VElementsDensity::Spacious),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum NewsFeedMode {
    Off,
    #[default]
    Partial,
    Full,
}

impl NewsFeedMode {
    pub const ALL: [NewsFeedMode; 3] = [NewsFeedMode::Off, NewsFeedMode::Partial, NewsFeedMode::Full];

    pub fn label(self) -> &'static str {
        match self {
            NewsFeedMode::Off => "Off",
            NewsFeedMode::Partial => "Partial",
            NewsFeedMode::Full => "Full",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            NewsFeedMode::Off => "off",
            NewsFeedMode::Partial => "partial",
            NewsFeedMode::Full => "full",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "off" | "none" => Some(NewsFeedMode::Off),
            "partial" | "compact" => Some(NewsFeedMode::Partial),
            "full" | "all" => Some(NewsFeedMode::Full),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AudioSpatialMode {
    #[default]
    Off,
    Spatial3D,
    ConcertHall,
    StudioClarity,
    LiveStage,
    BassBoost,
    AcousticLounge,
    NightMode,
    Custom,
}

fn deserialize_spatial_mode<'de, D>(deserializer: D) -> Result<AudioSpatialMode, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let val = serde_json::Value::deserialize(deserializer)?;
    if let Ok(mode) = serde_json::from_value::<AudioSpatialMode>(val.clone()) {
        return Ok(mode);
    }
    if let Some(raw) = val.as_str() {
        return Ok(AudioSpatialMode::from_id(raw).unwrap_or(AudioSpatialMode::Spatial3D));
    }
    Ok(AudioSpatialMode::Off)
}

impl AudioSpatialMode {
    pub const ALL: [AudioSpatialMode; 9] = [
        AudioSpatialMode::Off,
        AudioSpatialMode::Spatial3D,
        AudioSpatialMode::ConcertHall,
        AudioSpatialMode::StudioClarity,
        AudioSpatialMode::LiveStage,
        AudioSpatialMode::BassBoost,
        AudioSpatialMode::AcousticLounge,
        AudioSpatialMode::NightMode,
        AudioSpatialMode::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AudioSpatialMode::Off => "Flat",
            AudioSpatialMode::Spatial3D => "Spatial 3D",
            AudioSpatialMode::ConcertHall => "Concert Hall",
            AudioSpatialMode::StudioClarity => "Studio Clarity",
            AudioSpatialMode::LiveStage => "Live Stage",
            AudioSpatialMode::BassBoost => "Deep Bass",
            AudioSpatialMode::AcousticLounge => "Acoustic Lounge",
            AudioSpatialMode::NightMode => "Night Cinema",
            AudioSpatialMode::Custom => "Custom",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            AudioSpatialMode::Off => "Flat",
            AudioSpatialMode::Spatial3D => "3D",
            AudioSpatialMode::ConcertHall => "Hall",
            AudioSpatialMode::StudioClarity => "Clarity",
            AudioSpatialMode::LiveStage => "Stage",
            AudioSpatialMode::BassBoost => "Bass",
            AudioSpatialMode::AcousticLounge => "Lounge",
            AudioSpatialMode::NightMode => "Night",
            AudioSpatialMode::Custom => "Custom",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            AudioSpatialMode::Off => "off",
            AudioSpatialMode::Spatial3D => "spatial_3d",
            AudioSpatialMode::ConcertHall => "concert_hall",
            AudioSpatialMode::StudioClarity => "studio_clarity",
            AudioSpatialMode::LiveStage => "live_stage",
            AudioSpatialMode::BassBoost => "bass_boost",
            AudioSpatialMode::AcousticLounge => "acoustic_lounge",
            AudioSpatialMode::NightMode => "night_mode",
            AudioSpatialMode::Custom => "custom",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "off" | "normal" | "flat" => Some(AudioSpatialMode::Off),
            "spatial_3d" | "3d" | "cinema_3d" | "cinema_spatial" => Some(AudioSpatialMode::Spatial3D),
            "concert_hall" | "hall" => Some(AudioSpatialMode::ConcertHall),
            "studio_clarity" | "clarity" => Some(AudioSpatialMode::StudioClarity),
            "live_stage" | "stage" => Some(AudioSpatialMode::LiveStage),
            "bass_boost" | "bass" | "deep_bass" => Some(AudioSpatialMode::BassBoost),
            "acoustic_lounge" | "lounge" => Some(AudioSpatialMode::AcousticLounge),
            "night_mode" | "night" => Some(AudioSpatialMode::NightMode),
            "custom" => Some(AudioSpatialMode::Custom),
            _ => None,
        }
    }

    pub fn preset_eq_bands(self) -> Option<[f32; 10]> {
        match self {
            AudioSpatialMode::Off => Some([0.0; 10]),
            AudioSpatialMode::Spatial3D => Some([1.8, 1.4, 0.4, -0.6, 0.0, 0.6, 1.0, 1.4, 1.6, 1.2]),
            AudioSpatialMode::ConcertHall => Some([1.6, 1.2, 0.5, 0.0, 0.0, 0.5, 0.9, 1.2, 1.2, 0.8]),
            AudioSpatialMode::StudioClarity => Some([-1.0, -0.6, -0.2, 0.0, 0.8, 1.6, 2.0, 1.6, 1.0, 0.6]),
            AudioSpatialMode::LiveStage => Some([1.8, 1.2, 0.4, -0.5, 0.5, 1.1, 1.5, 1.6, 1.4, 1.0]),
            AudioSpatialMode::BassBoost => Some([3.5, 3.0, 1.8, 0.5, 0.0, -0.4, 0.2, 0.6, 0.8, 0.5]),
            AudioSpatialMode::AcousticLounge => Some([1.2, 1.0, 0.6, 0.5, 0.4, 0.9, 1.1, 0.8, 0.5, 0.3]),
            AudioSpatialMode::NightMode => Some([-1.5, -0.5, 0.6, 1.2, 1.6, 1.6, 0.8, 0.0, -0.8, -1.4]),
            AudioSpatialMode::Custom => None,
        }
    }
}

fn default_veil_custom_search() -> String {
    "https://searx.be/search?q={query}".to_string()
}

fn default_shield_mode() -> u8 {
    2
}

/// Community & privacy-preserving search engines available exclusively in **Vane Veil**.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VeilSearchEngine {
    Startpage,
    Searxng,
    #[default]
    GoogleGlobalNcr,
    Brave,
    DuckDuckGo,
    Custom,
}

impl VeilSearchEngine {
    pub const ALL: [VeilSearchEngine; 6] = [
        VeilSearchEngine::Startpage,
        VeilSearchEngine::Searxng,
        VeilSearchEngine::GoogleGlobalNcr,
        VeilSearchEngine::Brave,
        VeilSearchEngine::DuckDuckGo,
        VeilSearchEngine::Custom,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Startpage => "startpage",
            Self::Searxng => "searxng",
            Self::GoogleGlobalNcr => "google_ncr",
            Self::Brave => "brave",
            Self::DuckDuckGo => "duckduckgo",
            Self::Custom => "custom",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "startpage" | "anon_google" => Some(Self::Startpage),
            "searxng" | "searx" => Some(Self::Searxng),
            "google_ncr" | "google" | "ncr" => Some(Self::GoogleGlobalNcr),
            "brave" => Some(Self::Brave),
            "duckduckgo" | "ddg" => Some(Self::DuckDuckGo),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Startpage => "Startpage (Anon Google)",
            Self::Searxng => "SearXNG (Community)",
            Self::GoogleGlobalNcr => "Google",
            Self::Brave => "Brave Search",
            Self::DuckDuckGo => "DuckDuckGo (Unfiltered)",
            Self::Custom => "Custom Search",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Startpage => "Startpage",
            Self::Searxng => "SearXNG",
            Self::GoogleGlobalNcr => "Google",
            Self::Brave => "Brave",
            Self::DuckDuckGo => "DDG",
            Self::Custom => "Custom",
        }
    }

    pub fn search_url(self, encoded_query: &str, _gl_code: &str, custom_template: &str) -> String {
        match self {
            Self::Startpage => format!("https://www.startpage.com/sp/search?q={encoded_query}"),
            Self::Searxng => format!("https://searx.be/search?q={encoded_query}"),
            Self::GoogleGlobalNcr => SearchEngine::Google.search_url(encoded_query),
            Self::Brave => format!("https://search.brave.com/search?q={encoded_query}"),
            Self::DuckDuckGo => format!("https://duckduckgo.com/?q={encoded_query}&kp=-2&kl=wt-wt"),
            Self::Custom => {
                let tpl = custom_template.trim();
                if tpl.contains("{query}") {
                    tpl.replace("{query}", encoded_query)
                } else if tpl.contains("%s") {
                    tpl.replace("%s", encoded_query)
                } else if tpl.starts_with("http://") || tpl.starts_with("https://") {
                    format!("{tpl}{encoded_query}")
                } else {
                    format!("https://searx.be/search?q={encoded_query}")
                }
            }
        }
    }
}

/// Virtual region profile applied strictly inside **Vane Veil** sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum VeilRegion {
    #[default]
    Off,
    Switzerland,
    UnitedStates,
    Singapore,
    Netherlands,
    Japan,
}

impl VeilRegion {
    pub const ALL: [VeilRegion; 6] = [
        VeilRegion::Switzerland,
        VeilRegion::UnitedStates,
        VeilRegion::Singapore,
        VeilRegion::Netherlands,
        VeilRegion::Japan,
        VeilRegion::Off,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Switzerland => "ch",
            Self::UnitedStates => "us",
            Self::Singapore => "sg",
            Self::Netherlands => "nl",
            Self::Japan => "jp",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "off" | "direct" | "none" => Some(Self::Off),
            "ch" | "switzerland" => Some(Self::Switzerland),
            "us" | "usa" | "united_states" => Some(Self::UnitedStates),
            "sg" | "singapore" => Some(Self::Singapore),
            "nl" | "netherlands" => Some(Self::Netherlands),
            "jp" | "japan" => Some(Self::Japan),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off (Direct)",
            Self::Switzerland => "Switzerland",
            Self::UnitedStates => "United States",
            Self::Singapore => "Singapore",
            Self::Netherlands => "Netherlands",
            Self::Japan => "Japan",
        }
    }

    pub fn gl_code(self) -> &'static str {
        match self {
            Self::Off => "",
            Self::Switzerland => "ch",
            Self::UnitedStates => "us",
            Self::Singapore => "sg",
            Self::Netherlands => "nl",
            Self::Japan => "jp",
        }
    }

    pub fn accept_language(self) -> &'static str {
        match self {
            Self::Off => "",
            Self::Switzerland => "en-US,en;q=0.9,de-CH;q=0.8",
            Self::UnitedStates => "en-US,en;q=0.9",
            Self::Singapore => "en-SG,en;q=0.9",
            Self::Netherlands => "en-GB,en;q=0.9,nl-NL;q=0.8",
            Self::Japan => "en-US,en;q=0.9,ja-JP;q=0.8",
        }
    }

    pub fn timezone(self) -> &'static str {
        match self {
            Self::Off => "",
            Self::Switzerland => "Europe/Zurich",
            Self::UnitedStates => "America/New_York",
            Self::Singapore => "Asia/Singapore",
            Self::Netherlands => "Europe/Amsterdam",
            Self::Japan => "Asia/Tokyo",
        }
    }

    pub fn coords(self) -> Option<(f64, f64)> {
        match self {
            Self::Off => None,
            Self::Switzerland => Some((47.3769, 8.5417)),
            Self::UnitedStates => Some((40.7128, -74.0060)),
            Self::Singapore => Some((1.3521, 103.8198)),
            Self::Netherlands => Some((52.3676, 4.9041)),
            Self::Japan => Some((35.6762, 139.6503)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SearchEngine {
    #[default]
    Google,
    DuckDuckGo,
    Bing,
    Brave,
    Startpage,
}

impl SearchEngine {
    pub const ALL: [SearchEngine; 5] = [
        SearchEngine::Google,
        SearchEngine::DuckDuckGo,
        SearchEngine::Bing,
        SearchEngine::Brave,
        SearchEngine::Startpage,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SearchEngine::Google => "Google",
            SearchEngine::DuckDuckGo => "DuckDuckGo",
            SearchEngine::Bing => "Bing",
            SearchEngine::Brave => "Brave",
            SearchEngine::Startpage => "Startpage",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            SearchEngine::Google => "google",
            SearchEngine::DuckDuckGo => "duckduckgo",
            SearchEngine::Bing => "bing",
            SearchEngine::Brave => "brave",
            SearchEngine::Startpage => "startpage",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "google" => Some(SearchEngine::Google),
            "duckduckgo" => Some(SearchEngine::DuckDuckGo),
            "bing" => Some(SearchEngine::Bing),
            "brave" => Some(SearchEngine::Brave),
            "startpage" => Some(SearchEngine::Startpage),
            _ => None,
        }
    }

    pub fn search_url(self, encoded_query: &str) -> String {
        match self {
            SearchEngine::Google => {
                format!(
                    "https://www.google.com/search?gl=us&hl=en&pws=0&safe=off&nfpr=1&gws_rd=cr&q={encoded_query}"
                )
            }
            SearchEngine::DuckDuckGo => format!("https://duckduckgo.com/?q={encoded_query}"),
            SearchEngine::Bing => format!("https://www.bing.com/search?q={encoded_query}"),
            SearchEngine::Brave => format!("https://search.brave.com/search?q={encoded_query}"),
            SearchEngine::Startpage => {
                format!("https://www.startpage.com/sp/search?query={encoded_query}")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DnsProvider {
    #[default]
    Cloudflare,
    Quad9,
    Google,
    System,
}

impl DnsProvider {
    pub const ALL: [DnsProvider; 4] = [
        DnsProvider::Cloudflare,
        DnsProvider::Quad9,
        DnsProvider::Google,
        DnsProvider::System,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DnsProvider::Cloudflare => "Cloudflare (1.1.1.1)",
            DnsProvider::Quad9 => "Quad9 (9.9.9.9)",
            DnsProvider::Google => "Google (8.8.8.8)",
            DnsProvider::System => "System default",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            DnsProvider::Cloudflare => "cloudflare",
            DnsProvider::Quad9 => "quad9",
            DnsProvider::Google => "google",
            DnsProvider::System => "system",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "cloudflare" => Some(DnsProvider::Cloudflare),
            "quad9" => Some(DnsProvider::Quad9),
            "google" => Some(DnsProvider::Google),
            "system" => Some(DnsProvider::System),
            _ => None,
        }
    }

    pub fn doh_template(self) -> Option<&'static str> {
        match self {
            DnsProvider::Cloudflare => Some("https://cloudflare-dns.com/dns-query"),
            DnsProvider::Quad9 => Some("https://dns.quad9.net/dns-query"),
            DnsProvider::Google => Some("https://dns.google/dns-query"),
            DnsProvider::System => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StartupMode {
    #[default]
    NewTab,
    RestoreSession,
    SpecificPages,
}

impl StartupMode {
    pub const ALL: [StartupMode; 3] = [
        StartupMode::NewTab,
        StartupMode::RestoreSession,
        StartupMode::SpecificPages,
    ];

    pub fn label(self) -> &'static str {
        match self {
            StartupMode::NewTab => "Open the New Tab page",
            StartupMode::RestoreSession => "Continue where you left off",
            StartupMode::SpecificPages => "Open a specific page or set of pages",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            StartupMode::NewTab => "New Tab",
            StartupMode::RestoreSession => "Restore",
            StartupMode::SpecificPages => "Specific pages",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            StartupMode::NewTab => "newtab",
            StartupMode::RestoreSession => "restore",
            StartupMode::SpecificPages => "specific",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "newtab" => Some(StartupMode::NewTab),
            "restore" => Some(StartupMode::RestoreSession),
            "specific" => Some(StartupMode::SpecificPages),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SecurityLevel {
    Enhanced,
    #[default]
    Standard,
    Off,
}

impl SecurityLevel {
    pub const ALL: [SecurityLevel; 3] = [
        SecurityLevel::Enhanced,
        SecurityLevel::Standard,
        SecurityLevel::Off,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SecurityLevel::Enhanced => "Enhanced",
            SecurityLevel::Standard => "Standard",
            SecurityLevel::Off => "Off",
        }
    }

    pub fn to_u8(self) -> u8 {
        match self {
            SecurityLevel::Off => 0,
            SecurityLevel::Standard => 1,
            SecurityLevel::Enhanced => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DownloadStatus {
    InProgress,
    Paused,
    Completed,
    Canceled,
    Failed,
}

impl DownloadStatus {
    pub fn label(self) -> &'static str {
        match self {
            DownloadStatus::InProgress => "Downloading",
            DownloadStatus::Paused => "Paused",
            DownloadStatus::Completed => "Completed",
            DownloadStatus::Canceled => "Canceled",
            DownloadStatus::Failed => "Failed",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TabGroupColor {
    #[default]
    Blue,
    Rose,
    Emerald,
    Violet,
    Amber,
    Slate,
}

impl TabGroupColor {
    pub const ALL: [TabGroupColor; 6] = [
        TabGroupColor::Blue,
        TabGroupColor::Rose,
        TabGroupColor::Emerald,
        TabGroupColor::Violet,
        TabGroupColor::Amber,
        TabGroupColor::Slate,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TabGroupColor::Blue => "Blue",
            TabGroupColor::Rose => "Rose",
            TabGroupColor::Emerald => "Emerald",
            TabGroupColor::Violet => "Violet",
            TabGroupColor::Amber => "Amber",
            TabGroupColor::Slate => "Slate",
        }
    }

    pub fn next(self) -> Self {
        match self {
            TabGroupColor::Blue => TabGroupColor::Rose,
            TabGroupColor::Rose => TabGroupColor::Emerald,
            TabGroupColor::Emerald => TabGroupColor::Violet,
            TabGroupColor::Violet => TabGroupColor::Amber,
            TabGroupColor::Amber => TabGroupColor::Slate,
            TabGroupColor::Slate => TabGroupColor::Blue,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabGroup {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub color: TabGroupColor,
    #[serde(default)]
    pub collapsed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DownloadEntry {
    pub id: u64,
    pub filename: String,
    pub url: String,
    pub path: String,
    pub timestamp_secs: u64,
    pub status: DownloadStatus,
    #[serde(default)]
    pub size_bytes: u64,
    #[serde(default)]
    pub received_bytes: u64,
    #[serde(default)]
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ButtonMaterialStyle {
    #[default]
    LiquidGlass,
    WindowsMica,
    WindowsFluent,
    OpaqueMatte,
    MaterialYou,
}

impl ButtonMaterialStyle {
    pub const ALL: [ButtonMaterialStyle; 5] = [
        ButtonMaterialStyle::LiquidGlass,
        ButtonMaterialStyle::WindowsMica,
        ButtonMaterialStyle::WindowsFluent,
        ButtonMaterialStyle::OpaqueMatte,
        ButtonMaterialStyle::MaterialYou,
    ];

    pub fn id(self) -> &'static str {
        match self {
            ButtonMaterialStyle::LiquidGlass => "liquid_glass",
            ButtonMaterialStyle::WindowsMica => "windows_mica",
            ButtonMaterialStyle::WindowsFluent => "windows_fluent",
            ButtonMaterialStyle::OpaqueMatte => "opaque_matte",
            ButtonMaterialStyle::MaterialYou => "material_you",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ButtonMaterialStyle::LiquidGlass => "Liquid Glass",
            ButtonMaterialStyle::WindowsMica => "Mica",
            ButtonMaterialStyle::WindowsFluent => "Acrylic",
            ButtonMaterialStyle::OpaqueMatte => "Opaque Matte",
            ButtonMaterialStyle::MaterialYou => "Material You",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ButtonMaterialStyle::LiquidGlass => "Clear fluid optical glass with continuous luminous rim over dark aurora depth.",
            ButtonMaterialStyle::WindowsMica => "Calm ambient-tinted layered surface with crisp elevated cards and quiet hairlines.",
            ButtonMaterialStyle::WindowsFluent => "Frosted translucent glass with diffused blur, luminosity layer, and subtle grain.",
            ButtonMaterialStyle::OpaqueMatte => "Clean flat surfaces with sharp hairline borders and zero translucency overhead.",
            ButtonMaterialStyle::MaterialYou => "Soft dynamic tonal containers tinted by your active accent.",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "liquid_glass" | "liquid" | "glass" => Some(ButtonMaterialStyle::LiquidGlass),
            "windows_mica" | "mica" => Some(ButtonMaterialStyle::WindowsMica),
            "windows_fluent" | "windows_acrylic" | "acrylic" | "fluent" => {
                Some(ButtonMaterialStyle::WindowsFluent)
            }
            "opaque_matte" | "opaque" | "matte" => Some(ButtonMaterialStyle::OpaqueMatte),
            "material_you" | "m3" => Some(ButtonMaterialStyle::MaterialYou),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureEntry {
    pub id: String,
    pub title: String,
    pub source_url: String,
    pub mode: String,
    pub format: String,
    pub file_path: String,
    pub width: u32,
    pub height: u32,
    pub size_bytes: u64,
    pub timestamp_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WindowSurfaceStyle {
    #[default]
    Opaque,
    Transparent,
    Glass,
    LiquidGlass,
    MaterialYou,
}

impl WindowSurfaceStyle {
    pub const ALL: [WindowSurfaceStyle; 5] = [
        WindowSurfaceStyle::Opaque,
        WindowSurfaceStyle::Glass,
        WindowSurfaceStyle::Transparent,
        WindowSurfaceStyle::LiquidGlass,
        WindowSurfaceStyle::MaterialYou,
    ];

    pub fn label(self) -> &'static str {
        match self {
            WindowSurfaceStyle::Opaque => "Opaque",
            WindowSurfaceStyle::Glass => "Mica",
            WindowSurfaceStyle::Transparent => "Acrylic",
            WindowSurfaceStyle::LiquidGlass => "Liquid Glass",
            WindowSurfaceStyle::MaterialYou => "Material You",
        }
    }

    pub fn matching_button_material(self) -> ButtonMaterialStyle {
        match self {
            WindowSurfaceStyle::Opaque => ButtonMaterialStyle::OpaqueMatte,
            WindowSurfaceStyle::Glass => ButtonMaterialStyle::WindowsMica,
            WindowSurfaceStyle::Transparent => ButtonMaterialStyle::WindowsFluent,
            WindowSurfaceStyle::LiquidGlass => ButtonMaterialStyle::LiquidGlass,
            WindowSurfaceStyle::MaterialYou => ButtonMaterialStyle::MaterialYou,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            WindowSurfaceStyle::Opaque => "Opaque",
            WindowSurfaceStyle::Glass => "Mica",
            WindowSurfaceStyle::Transparent => "Acrylic",
            WindowSurfaceStyle::LiquidGlass => "Liquid",
            WindowSurfaceStyle::MaterialYou => "Material U",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            WindowSurfaceStyle::Opaque => "opaque",
            WindowSurfaceStyle::Transparent => "transparent",
            WindowSurfaceStyle::Glass => "glass",
            WindowSurfaceStyle::LiquidGlass => "liquid_glass",
            WindowSurfaceStyle::MaterialYou => "material_you",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "opaque" | "solid" => Some(WindowSurfaceStyle::Opaque),
            "transparent" | "acrylic" | "windows_acrylic" | "translucent" => {
                Some(WindowSurfaceStyle::Transparent)
            }
            "glass" | "mica" | "windows_mica" | "windows_glass" => Some(WindowSurfaceStyle::Glass),
            "liquid_glass" | "liquid" => Some(WindowSurfaceStyle::LiquidGlass),
            "material_you" | "material_u" | "material" | "m3" => {
                Some(WindowSurfaceStyle::MaterialYou)
            }
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Ink,
    Paper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AccentTheme {
    #[default]
    Cloud,
    Blossom,
    Sage,
    Lavender,
    Paper,
}

impl AccentTheme {
    pub const ALL: [AccentTheme; 5] = [
        AccentTheme::Cloud,
        AccentTheme::Blossom,
        AccentTheme::Sage,
        AccentTheme::Lavender,
        AccentTheme::Paper,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AccentTheme::Cloud => "Cloud",
            AccentTheme::Blossom => "Blossom",
            AccentTheme::Sage => "Sage",
            AccentTheme::Lavender => "Lavender",
            AccentTheme::Paper => "Paper",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            AccentTheme::Cloud => "cloud",
            AccentTheme::Blossom => "blossom",
            AccentTheme::Sage => "sage",
            AccentTheme::Lavender => "lavender",
            AccentTheme::Paper => "paper",
        }
    }

    pub fn from_id(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "cloud" => Some(AccentTheme::Cloud),
            "blossom" => Some(AccentTheme::Blossom),
            "sage" => Some(AccentTheme::Sage),
            "lavender" => Some(AccentTheme::Lavender),
            "paper" => Some(AccentTheme::Paper),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaneFocus {
    Primary,
    Secondary,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitViewState {
    pub enabled: bool,
    pub secondary_tab_id: Option<u64>,
    pub focused_pane: PaneFocus,
}

impl Default for SplitViewState {
    fn default() -> Self {
        Self {
            enabled: false,
            secondary_tab_id: None,
            focused_pane: PaneFocus::Primary,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShieldConfig {
    pub enabled: bool,
    pub custom_blocked_hosts: Vec<String>,
}

impl Default for ShieldConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            custom_blocked_hosts: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tab {
    pub id: u64,
    pub title: String,
    pub url: String,
    pub history_stack: Vec<String>,
    pub history_index: usize,
    #[serde(default = "default_zoom")]
    pub zoom: f64,
    #[serde(default)]
    pub suspended: bool,
    #[serde(default)]
    pub last_active_secs: u64,
    #[serde(default)]
    pub blocked_count: u32,
    #[serde(default)]
    pub is_private: bool,
    #[serde(default)]
    pub split_partner: Option<u64>,
    #[serde(default)]
    pub group_id: Option<u64>,
    #[serde(skip)]
    pub loading: bool,
    #[serde(default)]
    pub error: Option<String>,
}

impl Tab {
    pub fn new(id: u64, url: String) -> Self {
        let title = crate::url_util::short_title_for_url(&url);
        Self {
            id,
            title,
            url: url.clone(),
            history_stack: vec![url],
            history_index: 0,
            zoom: 1.0,
            suspended: false,
            last_active_secs: now_secs(),
            blocked_count: 0,
            is_private: false,
            split_partner: None,
            group_id: None,
            loading: false,
            error: None,
        }
    }

    pub fn new_private(id: u64, url: String) -> Self {
        let mut t = Self::new(id, url);
        t.is_private = true;
        t
    }

    pub fn can_go_back(&self) -> bool {
        self.history_index > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.history_index + 1 < self.history_stack.len()
    }

    pub fn push_url(&mut self, url: String) {
        if self.history_stack.get(self.history_index) == Some(&url) {
            return;
        }
        self.history_stack.truncate(self.history_index + 1);
        self.history_stack.push(url.clone());
        self.history_index = self.history_stack.len().saturating_sub(1);
        self.url = url.clone();
        self.title = crate::url_util::short_title_for_url(&url);
    }

    pub fn go_back_url(&mut self) -> Option<String> {
        if !self.can_go_back() {
            return None;
        }
        self.history_index -= 1;
        let target = self.history_stack[self.history_index].clone();
        self.url = target.clone();
        self.title = crate::url_util::short_title_for_url(&target);
        Some(target)
    }

    pub fn go_forward_url(&mut self) -> Option<String> {
        if !self.can_go_forward() {
            return None;
        }
        self.history_index += 1;
        let target = self.history_stack[self.history_index].clone();
        self.url = target.clone();
        self.title = crate::url_util::short_title_for_url(&target);
        Some(target)
    }

    pub fn touch(&mut self) {
        self.last_active_secs = now_secs();
        self.suspended = false;
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bookmark {
    pub title: String,
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkFolder {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub color: TabGroupColor,
    #[serde(default)]
    pub collapsed: bool,
    #[serde(default)]
    pub items: Vec<Bookmark>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub title: String,
    pub url: String,
    pub timestamp_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecognizedSongEntry {
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub album: String,
    #[serde(default)]
    pub genre: String,
    #[serde(default)]
    pub year: String,
    #[serde(default)]
    pub cover_url: String,
    #[serde(default)]
    pub track_url: String,
    #[serde(default)]
    pub timestamp_secs: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockedEvent {
    pub tab_id: u64,
    pub host: String,
    pub rule: String,
    pub timestamp_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStateSnapshot {
    pub version: u32,
    pub theme: ThemeMode,
    #[serde(default)]
    pub accent: AccentTheme,
    #[serde(default)]
    pub search_engine: SearchEngine,
    #[serde(default)]
    pub dns_provider: DnsProvider,
    #[serde(default)]
    pub proxy_url: String,
    #[serde(default = "default_true")]
    pub send_dnt: bool,
    #[serde(default = "default_true")]
    pub block_third_party_cookies: bool,
    #[serde(default = "default_true")]
    pub enable_drm: bool,
    #[serde(default = "default_true")]
    pub show_media_pill: bool,
    #[serde(default)]
    pub startup_mode: StartupMode,
    #[serde(default = "default_true")]
    pub show_newtab_pins: bool,
    #[serde(default = "default_true")]
    pub show_newtab_recent: bool,
    #[serde(default)]
    pub download_dir: String,
    #[serde(default)]
    pub engine_backend: VEngineBackend,
    #[serde(default)]
    pub news_feed_mode: NewsFeedMode,
    #[serde(default)]
    pub ask_download_location: bool,
    #[serde(default = "default_true")]
    pub auto_pip_on_switch: bool,
    #[serde(default = "default_audio_boost")]
    pub audio_boost_pct: u16,
    #[serde(default, deserialize_with = "deserialize_spatial_mode")]
    pub audio_spatial_mode: AudioSpatialMode,
    #[serde(default = "default_eq_bands")]
    pub audio_eq_bands: [f32; 10],
    #[serde(default = "default_spatial_width")]
    pub audio_spatial_width: u16,
    #[serde(default)]
    pub audio_ambience: u16,
    #[serde(default = "default_stage_depth")]
    pub audio_stage_depth: u16,
    #[serde(default)]
    pub audio_tweeter_air: i8,
    #[serde(default)]
    pub audio_sub_bass: i8,
    #[serde(default)]
    pub audio_lr_balance: i8,
    #[serde(default = "default_surround_mask")]
    pub audio_surround_mask: u8,
    #[serde(default = "default_true")]
    pub audio_headphone_mode: bool,
    #[serde(default)]
    pub auto_refresh_secs: u64,
    #[serde(default)]
    pub wallpaper_last_date: String,
    #[serde(default)]
    pub devtools_dock_bottom: bool,
    #[serde(default = "default_perm_ask")]
    pub site_perm_camera: String,
    #[serde(default = "default_perm_ask")]
    pub site_perm_mic: String,
    #[serde(default = "default_perm_ask")]
    pub site_perm_location: String,
    #[serde(default = "default_lang")]
    pub preferred_language: String,
    #[serde(default = "default_true")]
    pub pdf_studio_enabled: bool,
    #[serde(default)]
    pub enable_vane_ai: bool,
    #[serde(default = "default_true")]
    pub enable_vane_acoustics: bool,
    #[serde(default = "default_true")]
    pub enable_tab_previews: bool,
    #[serde(default = "default_true")]
    pub enable_privacy_report: bool,
    #[serde(default = "default_true")]
    pub enable_universal_search: bool,
    #[serde(default = "default_true")]
    pub enable_smart_memory: bool,
    #[serde(default = "default_true")]
    pub quick_search_show_history: bool,
    #[serde(default = "default_true")]
    pub quick_search_site_default: bool,
    #[serde(default = "default_quick_search_shortcuts")]
    pub quick_search_shortcuts: Vec<(String, String)>,
    #[serde(default = "default_true")]
    pub adblock_auto_update: bool,
    #[serde(default)]
    pub adblock_last_checked_secs: u64,
    #[serde(default)]
    pub newtab_wallpaper: String,
    #[serde(default = "default_wallpaper_auto_switch")]
    pub wallpaper_auto_switch: String,
    #[serde(default = "default_news_region")]
    pub news_region: String,
    #[serde(default = "default_news_category")]
    pub news_category: String,
    #[serde(default = "default_true")]
    pub auto_recover_tabs: bool,
    #[serde(default)]
    pub ai_panel_open: bool,
    #[serde(default = "default_ai_panel_width")]
    pub ai_panel_width: f32,
    #[serde(default)]
    pub custom_accent_hex: String,
    #[serde(default)]
    pub custom_sidebar_hex: String,
    #[serde(default)]
    pub custom_tab_hex: String,
    #[serde(default)]
    pub custom_handle_hex: String,
    #[serde(default = "default_split_ratio")]
    pub split_ratio: f32,
    #[serde(default = "default_sidebar_open")]
    pub sidebar_open: bool,
    #[serde(default = "default_sidebar_width")]
    pub sidebar_width: f32,
    pub idle_suspend_secs: u64,
    pub shield: ShieldConfig,
    pub split_view: SplitViewState,
    pub tabs: Vec<Tab>,
    #[serde(default)]
    pub tab_groups: Vec<TabGroup>,
    #[serde(default = "default_next_id")]
    pub next_tab_group_id: u64,
    pub active_tab_id: u64,
    pub next_tab_id: u64,
    pub bookmarks: Vec<Bookmark>,
    #[serde(default)]
    pub folders: Vec<BookmarkFolder>,
    #[serde(default = "default_next_folder_id")]
    pub next_folder_id: u64,
    pub history: Vec<HistoryEntry>,
    #[serde(default)]
    pub downloads: Vec<DownloadEntry>,
    #[serde(default = "default_next_id")]
    pub next_download_id: u64,
    pub blocked_log: Vec<BlockedEvent>,
    pub total_blocked: u64,
    pub disabled_extensions: BTreeSet<String>,
    #[serde(default = "default_true")]
    pub ext_developer_mode: bool,
    #[serde(default = "default_true")]
    pub ext_pin_new_to_toolbar: bool,
    #[serde(default)]
    pub pinned_extension_ids: Vec<String>,
    #[serde(default)]
    pub window_surface_style: WindowSurfaceStyle,
    #[serde(default)]
    pub button_material_style: ButtonMaterialStyle,
    #[serde(default)]
    pub custom_button_material: bool,
    #[serde(default)]
    pub liquid_glass_clear_lens: bool,
    #[serde(default)]
    pub captures: Vec<CaptureEntry>,
    #[serde(default = "default_true")]
    pub auto_group_on_open: bool,
    #[serde(default = "default_auto_group_rules")]
    pub auto_group_rules: Vec<AutoGroupRule>,
    #[serde(default = "default_true")]
    pub block_ad_popups: bool,
    #[serde(default)]
    pub shield_site_modes: std::collections::BTreeMap<String, u8>,
    #[serde(default)]
    pub shield_cosmetic_rules: std::collections::BTreeMap<String, Vec<String>>,
    #[serde(default)]
    pub ext_blocked_sites: std::collections::BTreeMap<String, Vec<String>>,
    #[serde(default = "default_newtab_card_style")]
    pub newtab_card_style: String,
    #[serde(default = "default_settings_icon_style")]
    pub settings_icon_style: String,
    #[serde(default = "default_nt_search_opacity")]
    pub nt_search_opacity: u8,
    #[serde(default = "default_nt_search_blur")]
    pub nt_search_blur: u8,
    #[serde(default = "default_nt_card_opacity")]
    pub nt_card_opacity: u8,
    #[serde(default = "default_nt_card_blur")]
    pub nt_card_blur: u8,
    #[serde(default = "default_nt_news_opacity")]
    pub nt_news_opacity: u8,
    #[serde(default = "default_nt_news_blur")]
    pub nt_news_blur: u8,
    #[serde(default)]
    pub vengine_render_mode: VEngineRenderMode,
    #[serde(default)]
    pub velements_density: VElementsDensity,
    #[serde(default)]
    pub reduce_motion: bool,
    #[serde(default)]
    pub veil_search_engine: VeilSearchEngine,
    #[serde(default = "default_veil_custom_search")]
    pub veil_custom_search_url: String,
    #[serde(default)]
    pub veil_region: VeilRegion,
    #[serde(default)]
    pub veil_proxy_url: String,
    #[serde(default = "default_shield_mode")]
    pub shield_default_mode: u8,
    #[serde(default)]
    pub shield_custom_rules: Vec<String>,
    #[serde(default)]
    pub shield_site_stats: std::collections::BTreeMap<String, [u32; 4]>,
    // Startup
    #[serde(default)]
    pub startup_urls: Vec<String>,
    #[serde(default)]
    pub launch_on_windows_startup: bool,
    // Performance
    #[serde(default = "default_true")]
    pub perf_issue_alerts: bool,
    #[serde(default = "default_true")]
    pub inactive_tabs_ring: bool,
    #[serde(default = "default_true")]
    pub show_hover_preview_memory: bool,
    #[serde(default)]
    pub always_active_sites: Vec<String>,
    #[serde(default = "default_true")]
    pub memory_saver_enabled: bool,
    #[serde(default)]
    pub energy_saver_enabled: bool,
    #[serde(default)]
    pub energy_saver_on_battery: bool,
    #[serde(default = "default_true")]
    pub preload_pages: bool,
    #[serde(default)]
    pub preload_extended: bool,
    // System
    #[serde(default)]
    pub run_in_background: bool,
    #[serde(default = "default_true")]
    pub hardware_acceleration: bool,
    #[serde(default = "default_true")]
    pub show_system_notifications: bool,
    // Security & Site Controls
    #[serde(default)]
    pub security_level: SecurityLevel,
    #[serde(default = "default_true")]
    pub always_use_https: bool,
    #[serde(default)]
    pub https_warn_private: bool,
    #[serde(default = "default_true")]
    pub enforce_transient_activation: bool,
    #[serde(default = "default_true")]
    pub neutralize_invisible_overlays: bool,
    #[serde(default = "default_true")]
    pub enforce_noopener: bool,
    #[serde(default = "default_true")]
    pub block_cross_origin_iframe_redirects: bool,
    #[serde(default = "default_true")]
    pub abusive_experience_enforcement: bool,
    #[serde(default)]
    pub abusive_blocked_sites: Vec<String>,
    #[serde(default)]
    pub cookie_allowed_sites: Vec<String>,
    #[serde(default = "default_true")]
    pub auto_revoke_unused_permissions: bool,
    #[serde(default = "default_true")]
    pub site_block_notifications: bool,
    #[serde(default)]
    pub site_block_location: bool,
    #[serde(default = "default_true")]
    pub site_allow_javascript: bool,
    #[serde(default = "default_true")]
    pub site_allow_images: bool,
    // Auto-updater & Vane Listen history
    #[serde(default)]
    pub paused_update_version: String,
    #[serde(default)]
    pub recognized_songs: Vec<RecognizedSongEntry>,
    // First-run guided tour completion (legacy saved states default to true)
    #[serde(default = "default_true")]
    pub onboarding_tour_done: bool,
}

impl Default for AppStateSnapshot {
    fn default() -> Self {
        let tab = Tab::new(1, "vane://newtab".to_string());
        Self {
            version: crate::store::STATE_VERSION,
            theme: ThemeMode::Paper,
            accent: AccentTheme::Cloud,
            search_engine: SearchEngine::Google,
            dns_provider: DnsProvider::Cloudflare,
            proxy_url: String::new(),
            send_dnt: true,
            block_third_party_cookies: true,
            enable_drm: true,
            show_media_pill: true,
            startup_mode: StartupMode::NewTab,
            show_newtab_pins: true,
            show_newtab_recent: true,
            download_dir: String::new(),
            engine_backend: VEngineBackend::WebView2,
            news_feed_mode: NewsFeedMode::Partial,
            ask_download_location: false,
            auto_pip_on_switch: true,
            audio_boost_pct: 100,
            audio_spatial_mode: AudioSpatialMode::Off,
            audio_eq_bands: [0.0; 10],
            audio_spatial_width: 100,
            audio_ambience: 0,
            audio_stage_depth: 55,
            audio_tweeter_air: 0,
            audio_sub_bass: 0,
            audio_lr_balance: 0,
            audio_surround_mask: 0x3F,
            audio_headphone_mode: true,
            auto_refresh_secs: 0,
            wallpaper_last_date: String::new(),
            devtools_dock_bottom: false,
            site_perm_camera: "ask".to_string(),
            site_perm_mic: "ask".to_string(),
            site_perm_location: "ask".to_string(),
            preferred_language: "en-US".to_string(),
            pdf_studio_enabled: true,
            enable_vane_ai: false,
            enable_vane_acoustics: true,
            enable_tab_previews: true,
            enable_privacy_report: true,
            enable_universal_search: true,
            enable_smart_memory: true,
            quick_search_show_history: true,
            quick_search_site_default: true,
            quick_search_shortcuts: default_quick_search_shortcuts(),
            adblock_auto_update: true,
            adblock_last_checked_secs: 0,
            newtab_wallpaper: String::new(),
            wallpaper_auto_switch: "off".to_string(),
            news_region: "global".to_string(),
            news_category: "all".to_string(),
            auto_recover_tabs: true,
            ai_panel_open: false,
            ai_panel_width: 380.0,
            custom_accent_hex: String::new(),
            custom_sidebar_hex: String::new(),
            custom_tab_hex: String::new(),
            custom_handle_hex: String::new(),
            split_ratio: 0.5,
            sidebar_open: true,
            sidebar_width: 248.0,
            idle_suspend_secs: 300,
            shield: ShieldConfig::default(),
            split_view: SplitViewState::default(),
            tabs: vec![tab],
            tab_groups: Vec::new(),
            next_tab_group_id: 1,
            active_tab_id: 1,
            next_tab_id: 2,
            bookmarks: vec![
                Bookmark {
                    title: "Rust".to_string(),
                    url: "https://www.rust-lang.org/".to_string(),
                },
                Bookmark {
                    title: "Google".to_string(),
                    url: "https://www.google.com/".to_string(),
                },
                Bookmark {
                    title: "YouTube".to_string(),
                    url: "https://www.youtube.com/".to_string(),
                },
                Bookmark {
                    title: "GitHub".to_string(),
                    url: "https://github.com/".to_string(),
                },
            ],
            folders: Vec::new(),
            next_folder_id: 1,
            history: Vec::new(),
            downloads: Vec::new(),
            next_download_id: 1,
            blocked_log: Vec::new(),
            total_blocked: 0,
            disabled_extensions: BTreeSet::new(),
            ext_developer_mode: false,
            ext_pin_new_to_toolbar: true,
            pinned_extension_ids: Vec::new(),
            window_surface_style: WindowSurfaceStyle::Opaque,
            button_material_style: ButtonMaterialStyle::OpaqueMatte,
            custom_button_material: false,
            liquid_glass_clear_lens: false,
            captures: Vec::new(),
            auto_group_on_open: true,
            auto_group_rules: default_auto_group_rules(),
            block_ad_popups: true,
            shield_site_modes: std::collections::BTreeMap::new(),
            shield_cosmetic_rules: std::collections::BTreeMap::new(),
            ext_blocked_sites: std::collections::BTreeMap::new(),
            newtab_card_style: default_newtab_card_style(),
            settings_icon_style: default_settings_icon_style(),
            nt_search_opacity: default_nt_search_opacity(),
            nt_search_blur: default_nt_search_blur(),
            nt_card_opacity: default_nt_card_opacity(),
            nt_card_blur: default_nt_card_blur(),
            nt_news_opacity: default_nt_news_opacity(),
            nt_news_blur: default_nt_news_blur(),
            vengine_render_mode: VEngineRenderMode::default(),
            velements_density: VElementsDensity::default(),
            reduce_motion: false,
            veil_search_engine: VeilSearchEngine::default(),
            veil_custom_search_url: default_veil_custom_search(),
            veil_region: VeilRegion::default(),
            veil_proxy_url: String::new(),
            shield_default_mode: default_shield_mode(),
            shield_custom_rules: Vec::new(),
            shield_site_stats: std::collections::BTreeMap::new(),
            startup_urls: Vec::new(),
            launch_on_windows_startup: false,
            perf_issue_alerts: true,
            inactive_tabs_ring: true,
            show_hover_preview_memory: true,
            always_active_sites: Vec::new(),
            memory_saver_enabled: true,
            energy_saver_enabled: false,
            energy_saver_on_battery: false,
            preload_pages: true,
            preload_extended: false,
            run_in_background: false,
            hardware_acceleration: true,
            show_system_notifications: true,
            security_level: SecurityLevel::Standard,
            always_use_https: true,
            https_warn_private: false,
            enforce_transient_activation: true,
            neutralize_invisible_overlays: true,
            enforce_noopener: true,
            block_cross_origin_iframe_redirects: true,
            abusive_experience_enforcement: true,
            abusive_blocked_sites: Vec::new(),
            cookie_allowed_sites: Vec::new(),
            auto_revoke_unused_permissions: true,
            site_block_notifications: true,
            site_block_location: false,
            site_allow_javascript: true,
            site_allow_images: true,
            paused_update_version: String::new(),
            recognized_songs: Vec::new(),
            onboarding_tour_done: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_history_steps_back_forward_and_truncates_on_push() {
        let mut t = Tab::new(1, "vane://newtab".to_string());
        assert!(!t.can_go_back());
        assert!(!t.can_go_forward());

        t.push_url("https://example.com/".to_string());
        t.push_url("https://www.rust-lang.org/".to_string());
        assert!(t.can_go_back());
        assert!(!t.can_go_forward());

        assert_eq!(t.go_back_url().as_deref(), Some("https://example.com/"));
        assert!(t.can_go_forward());
        assert_eq!(t.go_forward_url().as_deref(), Some("https://www.rust-lang.org/"));

        t.go_back_url();
        t.push_url("https://www.google.com/".to_string());
        assert!(!t.can_go_forward());
        assert_eq!(t.history_stack.len(), 3);
    }

    #[test]
    fn snapshot_defaults_sidebar_and_folder_fields_when_absent_in_v3_json() {
        let snap = AppStateSnapshot::default();
        assert_eq!(snap.theme, ThemeMode::Paper);
        let mut val = serde_json::to_value(&snap).unwrap();
        let obj = val.as_object_mut().unwrap();
        obj.remove("accent");
        obj.remove("search_engine");
        obj.remove("startup_mode");
        obj.remove("show_newtab_pins");
        obj.remove("show_newtab_recent");
        obj.remove("download_dir");
        obj.remove("split_ratio");
        obj.remove("downloads");
        obj.remove("next_download_id");
        obj.remove("sidebar_open");
        obj.remove("sidebar_width");
        obj.remove("folders");
        obj.remove("next_folder_id");
        obj.remove("tab_groups");
        obj.remove("next_tab_group_id");
        if let Some(tabs) = obj.get_mut("tabs").and_then(|v| v.as_array_mut()) {
            for t in tabs {
                if let Some(to) = t.as_object_mut() {
                    to.remove("group_id");
                }
            }
        }
        let parsed: AppStateSnapshot = serde_json::from_value(val).unwrap();
        assert_eq!(parsed.accent, AccentTheme::Cloud);
        assert_eq!(parsed.search_engine, SearchEngine::Google);
        assert_eq!(parsed.startup_mode, StartupMode::NewTab);
        assert!(parsed.always_use_https);
        assert!(parsed.enforce_transient_activation);
        assert!(parsed.neutralize_invisible_overlays);
        assert!(parsed.enforce_noopener);
        assert!(parsed.block_cross_origin_iframe_redirects);
        assert!(parsed.abusive_experience_enforcement);
        assert!(parsed.hardware_acceleration);
        assert!(parsed.memory_saver_enabled);
        assert!(parsed.show_newtab_pins);
        assert!(parsed.show_newtab_recent);
        let legacy_folder: BookmarkFolder =
            serde_json::from_str(r#"{"id":1,"name":"Reading"}"#).unwrap();
        assert_eq!(legacy_folder.color, TabGroupColor::Blue);
        assert!(!legacy_folder.collapsed);
        assert!(legacy_folder.items.is_empty());
        assert!(parsed.download_dir.is_empty());
        assert!((parsed.split_ratio - 0.5).abs() < f32::EPSILON);
        assert!(parsed.downloads.is_empty());
        assert_eq!(parsed.next_download_id, 1);
        assert!(parsed.sidebar_open);
        assert!((parsed.sidebar_width - 248.0).abs() < f32::EPSILON);
        assert!(parsed.folders.is_empty());
        assert_eq!(parsed.next_folder_id, 1);
        assert!(parsed.tab_groups.is_empty());
        assert_eq!(parsed.next_tab_group_id, 1);
        assert_eq!(parsed.tabs[0].group_id, None);
    }

    #[test]
    fn search_engine_startup_and_downloads_round_trip() {
        for engine in SearchEngine::ALL {
            let json = serde_json::to_string(&engine).unwrap();
            let decoded: SearchEngine = serde_json::from_str(&json).unwrap();
            assert_eq!(decoded, engine);
            assert_eq!(SearchEngine::from_id(engine.id()), Some(engine));
            assert!(engine.search_url("rust").contains("rust"));
        }
        assert_eq!(StartupMode::from_id("restore"), Some(StartupMode::RestoreSession));
        assert_eq!(StartupMode::from_id("newtab"), Some(StartupMode::NewTab));
        assert_eq!(StartupMode::from_id("other"), None);

        let entry = DownloadEntry {
            id: 7,
            filename: "vane.zip".to_string(),
            url: "https://example.com/vane.zip".to_string(),
            path: "C:\\Users\\demo\\Downloads\\vane.zip".to_string(),
            timestamp_secs: 100,
            status: DownloadStatus::Completed,
            size_bytes: 2048,
            received_bytes: 2048,
            total_bytes: 2048,
        };
        let encoded = serde_json::to_string(&entry).unwrap();
        let decoded: DownloadEntry = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, entry);
        assert_eq!(decoded.status.label(), "Completed");
    }

    #[test]
    fn tab_group_and_colors_round_trip() {
        for color in TabGroupColor::ALL {
            let json = serde_json::to_string(&color).unwrap();
            let decoded: TabGroupColor = serde_json::from_str(&json).unwrap();
            assert_eq!(decoded, color);
            assert!(!color.label().is_empty());
            let _ = color.next();
        }
        let group = TabGroup {
            id: 3,
            name: "Work".to_string(),
            color: TabGroupColor::Emerald,
            collapsed: true,
        };
        let encoded = serde_json::to_string(&group).unwrap();
        let decoded: TabGroup = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, group);
    }

    #[test]
    fn accent_theme_all_variants_round_trip_serde_and_ids() {
        for accent in AccentTheme::ALL {
            let json = serde_json::to_string(&accent).unwrap();
            let decoded: AccentTheme = serde_json::from_str(&json).unwrap();
            assert_eq!(decoded, accent);
            assert_eq!(AccentTheme::from_id(accent.id()), Some(accent));
            assert!(!accent.label().is_empty());
        }
        assert_eq!(AccentTheme::from_id("unknown"), None);
    }

    #[test]
    fn v1_enums_and_legacy_defaults_round_trip() {
        for b in VEngineBackend::ALL {
            let json = serde_json::to_string(&b).unwrap();
            assert_eq!(serde_json::from_str::<VEngineBackend>(&json).unwrap(), b);
            assert_eq!(VEngineBackend::from_id(b.id()), Some(b));
        }
        for m in NewsFeedMode::ALL {
            let json = serde_json::to_string(&m).unwrap();
            assert_eq!(serde_json::from_str::<NewsFeedMode>(&json).unwrap(), m);
            assert_eq!(NewsFeedMode::from_id(m.id()), Some(m));
        }
        for s in AudioSpatialMode::ALL {
            let json = serde_json::to_string(&s).unwrap();
            assert_eq!(serde_json::from_str::<AudioSpatialMode>(&json).unwrap(), s);
            assert_eq!(AudioSpatialMode::from_id(s.id()), Some(s));
        }
        let mut val = serde_json::to_value(AppStateSnapshot::default()).unwrap();
        let obj = val.as_object_mut().unwrap();
        for k in [
            "engine_backend",
            "news_feed_mode",
            "ask_download_location",
            "auto_pip_on_switch",
            "audio_boost_pct",
            "audio_spatial_mode",
            "quick_search_show_history",
            "quick_search_site_default",
            "quick_search_shortcuts",
            "adblock_auto_update",
            "adblock_last_checked_secs",
            "newtab_wallpaper",
            "wallpaper_auto_switch",
            "news_region",
            "news_category",
            "auto_recover_tabs",
            "ai_panel_open",
            "ai_panel_width",
            "custom_accent_hex",
            "custom_sidebar_hex",
            "custom_tab_hex",
            "custom_handle_hex",
        ] {
            obj.remove(k);
        }
        let parsed: AppStateSnapshot = serde_json::from_value(val).unwrap();
        assert_eq!(parsed.engine_backend, VEngineBackend::WebView2);
        assert_eq!(parsed.news_feed_mode, NewsFeedMode::Partial);
        assert!(!parsed.ask_download_location);
        assert!(parsed.auto_pip_on_switch);
        assert_eq!(parsed.audio_boost_pct, 100);
        assert_eq!(parsed.audio_spatial_mode, AudioSpatialMode::Off);
        assert!(parsed.quick_search_show_history);
        assert!(parsed.quick_search_site_default);
        assert!(!parsed.quick_search_shortcuts.is_empty());
        assert!(parsed.adblock_auto_update);
        assert_eq!(parsed.adblock_last_checked_secs, 0);
        assert!(parsed.newtab_wallpaper.is_empty());
        assert_eq!(parsed.wallpaper_auto_switch, "off");
        assert_eq!(parsed.news_region, "global");
        assert_eq!(parsed.news_category, "all");
        assert!(parsed.auto_recover_tabs);
        assert!(!parsed.ai_panel_open);
        assert!((parsed.ai_panel_width - 380.0).abs() < f32::EPSILON);
        assert!(parsed.custom_accent_hex.is_empty());
        assert!(parsed.custom_sidebar_hex.is_empty());
        assert!(parsed.custom_tab_hex.is_empty());
        assert!(parsed.custom_handle_hex.is_empty());
        assert_eq!(AudioSpatialMode::Spatial3D.label(), "Spatial 3D");
        assert_eq!(AudioSpatialMode::Spatial3D.short_label(), "3D");
    }

    #[test]
    fn legacy_unknown_spatial_mode_string_deserializes_to_spatial_3d() {
        let mut val = serde_json::to_value(AppStateSnapshot::default()).unwrap();
        val["audio_spatial_mode"] = serde_json::Value::String("legacy_cinema_preset".to_string());
        let parsed: AppStateSnapshot = serde_json::from_value(val).unwrap();
        assert_eq!(parsed.audio_spatial_mode, AudioSpatialMode::Spatial3D);
    }

    #[test]
    fn bookmark_folder_emoji_icon_round_trips_and_defaults_empty() {
        let folder = BookmarkFolder {
            id: 42,
            name: "Work".to_string(),
            icon: "🚀".to_string(),
            color: TabGroupColor::Blue,
            collapsed: false,
            items: Vec::new(),
        };
        let json = serde_json::to_string(&folder).unwrap();
        let back: BookmarkFolder = serde_json::from_str(&json).unwrap();
        assert_eq!(back.icon, "🚀");

        let legacy = r#"{"id":7,"name":"Old","items":[]}"#;
        let parsed: BookmarkFolder = serde_json::from_str(legacy).unwrap();
        assert_eq!(parsed.icon, "");
    }

    #[test]
    fn vengine_render_mode_and_velements_density_round_trip_and_default() {
        for mode in VEngineRenderMode::ALL {
            let json = serde_json::to_string(&mode).unwrap();
            assert_eq!(serde_json::from_str::<VEngineRenderMode>(&json).unwrap(), mode);
            assert_eq!(VEngineRenderMode::from_id(mode.id()), Some(mode));
            assert!(!mode.label().is_empty());
            assert!(!mode.short_label().is_empty());
        }
        assert_eq!(VEngineRenderMode::from_id("unknown"), None);

        for d in VElementsDensity::ALL {
            let json = serde_json::to_string(&d).unwrap();
            assert_eq!(serde_json::from_str::<VElementsDensity>(&json).unwrap(), d);
            assert_eq!(VElementsDensity::from_id(d.id()), Some(d));
            assert!(!d.label().is_empty());
        }
        assert_eq!(VElementsDensity::from_id("unknown"), None);

        let mut val = serde_json::to_value(AppStateSnapshot::default()).unwrap();
        let obj = val.as_object_mut().unwrap();
        obj.remove("vengine_render_mode");
        obj.remove("velements_density");
        for k in [
            "nt_search_opacity",
            "nt_search_blur",
            "nt_card_opacity",
            "nt_card_blur",
            "nt_news_opacity",
            "nt_news_blur",
        ] {
            obj.remove(k);
        }
        let parsed: AppStateSnapshot = serde_json::from_value(val).unwrap();
        assert_eq!(parsed.vengine_render_mode, VEngineRenderMode::HybridMigration);
        assert_eq!(parsed.velements_density, VElementsDensity::Auto);
        assert_eq!(parsed.nt_search_opacity, 94);
        assert_eq!(parsed.nt_search_blur, 24);
        assert_eq!(parsed.nt_card_opacity, 84);
        assert_eq!(parsed.nt_card_blur, 20);
        assert_eq!(parsed.nt_news_opacity, 88);
        assert_eq!(parsed.nt_news_blur, 18);
        for st in [DownloadStatus::InProgress, DownloadStatus::Paused, DownloadStatus::Completed, DownloadStatus::Canceled, DownloadStatus::Failed] {
            let s = serde_json::to_string(&st).unwrap();
            assert_eq!(serde_json::from_str::<DownloadStatus>(&s).unwrap(), st);
            assert!(!st.label().is_empty());
        }
    }

    #[test]
    fn veil_search_and_region_round_trip_and_urls() {
        for e in VeilSearchEngine::ALL {
            let j = serde_json::to_string(&e).unwrap();
            assert_eq!(serde_json::from_str::<VeilSearchEngine>(&j).unwrap(), e);
            assert_eq!(VeilSearchEngine::from_id(e.id()), Some(e));
        }
        for r in VeilRegion::ALL {
            let j = serde_json::to_string(&r).unwrap();
            assert_eq!(serde_json::from_str::<VeilRegion>(&j).unwrap(), r);
            assert_eq!(VeilRegion::from_id(r.id()), Some(r));
        }
        let sp = VeilSearchEngine::Startpage.search_url("rust+lang", "ch", "");
        assert!(sp.contains("startpage.com/sp/search?q=rust+lang"));
        let sx = VeilSearchEngine::Searxng.search_url("rust+lang", "ch", "");
        assert!(sx.contains("searx.be/search?q=rust+lang"));
        let gn = VeilSearchEngine::GoogleGlobalNcr.search_url("test", "sg", "");
        assert!(gn.contains("https://www.google.com/search?") && gn.contains("q=test"));
        assert_eq!(VeilSearchEngine::default(), VeilSearchEngine::GoogleGlobalNcr);
        assert_eq!(VeilRegion::default(), VeilRegion::Off);
        let cust = VeilSearchEngine::Custom.search_url("hello", "ch", "https://whoogle.local/search?q={query}");
        assert_eq!(cust, "https://whoogle.local/search?q=hello");
    }

    #[test]
    fn button_material_and_capture_entry_round_trip() {
        for m in ButtonMaterialStyle::ALL {
            let j = serde_json::to_string(&m).unwrap();
            assert_eq!(serde_json::from_str::<ButtonMaterialStyle>(&j).unwrap(), m);
            assert_eq!(ButtonMaterialStyle::from_id(m.id()), Some(m));
            assert!(!m.label().is_empty() && !m.description().is_empty());
            assert!(!m.label().contains("Windows"), "label must not include Windows prefix: {}", m.label());
        }
        for s in WindowSurfaceStyle::ALL {
            assert!(!s.label().contains("Windows"), "surface label must not include Windows prefix: {}", s.label());
        }
        assert_eq!(WindowSurfaceStyle::Glass.matching_button_material(), ButtonMaterialStyle::WindowsMica);
        assert_eq!(WindowSurfaceStyle::Transparent.matching_button_material(), ButtonMaterialStyle::WindowsFluent);
        assert_eq!(WindowSurfaceStyle::LiquidGlass.matching_button_material(), ButtonMaterialStyle::LiquidGlass);
        let entry = CaptureEntry {
            id: "cap_1".to_string(),
            title: "Example Page".to_string(),
            source_url: "https://example.com".to_string(),
            mode: "region".to_string(),
            format: "png".to_string(),
            file_path: "C:\\Vane\\cap_1.png".to_string(),
            width: 1280,
            height: 720,
            size_bytes: 12345,
            timestamp_ms: 1_700_000_000_000,
        };
        let s = serde_json::to_string(&entry).unwrap();
        assert_eq!(serde_json::from_str::<CaptureEntry>(&s).unwrap(), entry);
    }

    #[test]
    fn liquid_glass_clear_lens_defaults_false_and_round_trips() {
        let mut st = AppStateSnapshot::default();
        assert!(!st.liquid_glass_clear_lens);
        let mut val = serde_json::to_value(&st).unwrap();
        val.as_object_mut().unwrap().remove("liquid_glass_clear_lens");
        let legacy: AppStateSnapshot = serde_json::from_value(val).unwrap();
        assert!(!legacy.liquid_glass_clear_lens);
        st.liquid_glass_clear_lens = true;
        let json = serde_json::to_string(&st).unwrap();
        let decoded: AppStateSnapshot = serde_json::from_str(&json).unwrap();
        assert!(decoded.liquid_glass_clear_lens);
    }

    #[test]
    fn fresh_default_state_enforces_hardened_security_and_clean_favorites() {
        let st = AppStateSnapshot::default();
        assert_eq!(st.window_surface_style, WindowSurfaceStyle::Opaque);
        assert_eq!(st.button_material_style, ButtonMaterialStyle::OpaqueMatte);
        assert!(!st.onboarding_tour_done);
        assert!(!st.ext_developer_mode);
        assert!(st.always_use_https);
        assert!(st.enforce_transient_activation);
        assert!(st.neutralize_invisible_overlays);
        assert!(st.enforce_noopener);
        assert!(st.block_cross_origin_iframe_redirects);
        assert!(st.abusive_experience_enforcement);
        assert!(st.block_third_party_cookies);
        assert!(st.block_ad_popups);
        assert!(st.shield.enabled);
        assert!(st.bookmarks.iter().any(|b| b.title == "Rust" && b.url == "https://www.rust-lang.org/"));

        // Legacy saved state missing onboarding_tour_done defaults to true so existing users aren't interrupted
        let mut val = serde_json::to_value(&st).unwrap();
        val.as_object_mut().unwrap().remove("onboarding_tour_done");
        let legacy: AppStateSnapshot = serde_json::from_value(val).unwrap();
        assert!(legacy.onboarding_tour_done);
    }
}
