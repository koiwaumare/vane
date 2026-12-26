//! `vRenderM` Native Backend adapter powered by **VaneSDK** (`crates/vane-sdk`).
//!
//! Spawns a background worker running `vane_sdk::VRenderPipeline` (TLS 1.2/1.3,
//! HTTP/2, Gzip/Deflate, cookies, DoH diagnostics, external CSS, concurrent
//! PNG/JPEG image decode, HTML forms, tables, and inline styling) with **zero
//! WebView2 host process**.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

use url::Url;

pub use vane_sdk::{
    compute_card_grid_layout, compute_hero_flex_layout, eval_repl_snippet, parse_html, VCardItem,
    VColor, VDecodedImage, VFormField, VHttpMethod, VInlineSpan, VJsConsoleEntry,
    VJsExecutionReport, VLayoutRect, VMediaHero, VNetClient, VNetRequest, VRenderBlock,
    VRenderDocument, VRenderPipeline, VANE_SDK_VERSION,
};

/// Widevine / PlayReady DRM-locked hosts routed to the on-demand Compatibility Host
/// when running `vEngine` CEF 158 Windowless OSR in automatic DRM fallback mode.
const DRM_ONLY_HOSTS: &[&str] = &[
    "netflix.com",
    "open.spotify.com",
    "spotify.com",
    "disneyplus.com",
    "primevideo.com",
    "max.com",
    "hulu.com",
    "tv.apple.com",
];

pub fn is_drm_only_host(raw_url: &str) -> bool {
    let Ok(parsed) = Url::parse(raw_url.trim()) else {
        return false;
    };
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let bare = host.trim().to_ascii_lowercase();
    let bare = bare.strip_prefix("www.").unwrap_or(&bare);
    DRM_ONLY_HOSTS
        .iter()
        .any(|h| bare == *h || bare.ends_with(&format!(".{h}")))
}

/// Heavy DRM / SPA hosts kept on the compatibility host in legacy `VaneSDK` mode.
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

pub struct VRenderMFetcher {
    tx: Sender<(u64, VNetRequest)>,
    rx: Receiver<(u64, VRenderDocument)>,
    pub net: Arc<VNetClient>,
}

impl Default for VRenderMFetcher {
    fn default() -> Self {
        Self::new()
    }
}

impl VRenderMFetcher {
    pub fn new() -> Self {
        let net = Arc::new(VNetClient::new());
        let pipeline = VRenderPipeline::new(Arc::clone(&net));
        let (req_tx, req_rx) = mpsc::channel::<(u64, VNetRequest)>();
        let (res_tx, res_rx) = mpsc::channel::<(u64, VRenderDocument)>();
        thread::Builder::new()
            .name("vanesdk-vrenderm".to_string())
            .spawn(move || {
                while let Ok((tab_id, req)) = req_rx.recv() {
                    let doc = pipeline.fetch_and_render(req);
                    if res_tx.send((tab_id, doc)).is_err() {
                        break;
                    }
                }
            })
            .ok();
        Self {
            tx: req_tx,
            rx: res_rx,
            net,
        }
    }

    pub fn fetch(&self, tab_id: u64, url: String) {
        self.fetch_with_privacy(tab_id, url, false);
    }

    pub fn fetch_with_privacy(&self, tab_id: u64, url: String, private_mode: bool) {
        let mut req = VNetRequest::get(url);
        req.private_mode = private_mode;
        let _ = self.tx.send((tab_id, req));
    }

    pub fn submit_form(&self, tab_id: u64, req: VNetRequest) {
        let _ = self.tx.send((tab_id, req));
    }

    pub fn poll(&self) -> Vec<(u64, VRenderDocument)> {
        let mut out = Vec::new();
        while let Ok(item) = self.rx.try_recv() {
            out.push(item);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_heavy_webapp_hosts_accurately() {
        assert!(is_heavy_webapp_host("https://www.youtube.com/watch?v=abc"));
        assert!(is_heavy_webapp_host("https://docs.google.com/document/d/1"));
        assert!(!is_heavy_webapp_host("https://example.com/"));
        assert!(!is_heavy_webapp_host("https://www.rust-lang.org/"));
    }

    #[test]
    fn identifies_drm_only_hosts_accurately() {
        assert!(is_drm_only_host("https://www.netflix.com/browse"));
        assert!(is_drm_only_host("https://open.spotify.com/"));
        assert!(is_drm_only_host("https://www.disneyplus.com/home"));
        assert!(!is_drm_only_host("https://www.youtube.com/"));
        assert!(!is_drm_only_host("https://www.google.com/"));
        assert!(!is_drm_only_host("https://github.com/"));
    }
}
