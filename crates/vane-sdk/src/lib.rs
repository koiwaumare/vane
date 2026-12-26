//! **VaneSDK `v0.5.0`** — Hybrid browser platform SDK powering `VaneOS` -> `vEngine`.
//!
//! Modules:
//! - `net`: WinHTTP TLS 1.2/1.3 + HTTP/2 + Gzip/Deflate + Cookies + DoH + LRU cache
//! - `dom`: Pure-Rust `vHTML5` arena DOM builder with live query/mutation APIs
//! - `css`: Pure-Rust `vCSS` cascade resolver & color parser
//! - `js`: Pure-Rust **`vJS`** ECMAScript runtime (`boa_engine`) + Web/DOM bridge
//! - `layout`: Real **`taffy`** CSS Flexbox & CSS Grid layout solver
//! - `media`: Pure-Rust PNG, WebP, GIF (`image`), JPEG (`zune-jpeg`) & SVG (`resvg`) stack
//! - `hydrate`: SPA hydration (YouTube, Next.js, OpenGraph / JSON-LD)
//! - `render`: `vRenderM` rich display list & concurrent pipeline
//! - `plugin`: Official VaneSDK capability manifest & module trait

pub mod css;
pub mod dom;
pub mod hydrate;
pub mod js;
pub mod layout;
pub mod media;
pub mod net;
pub mod plugin;
pub mod render;
pub mod shield;

pub use css::{parse_css_color, parse_stylesheet, resolve_page_theme, resolve_tree_styles, VColor, VCssRule, VStyle, VTextAlign};
pub use dom::{decode_html_entities, parse_html, VDomNode, VHtmlTree, VNodeKind};
pub use hydrate::{try_hydrate, VCardItem, VHydrationResult, VMediaHero};
pub use js::{eval_repl_snippet, execute_page_scripts, VJsConsoleEntry, VJsExecutionReport};
pub use layout::{compute_card_grid_layout, compute_hero_flex_layout, VLayoutRect};
pub use media::{decode_image_rgba, VDecodedImage};
pub use net::{VHttpMethod, VNetCache, VNetClient, VNetCookieJar, VNetRequest, VNetResponse};
pub use plugin::{sdk_info, VaneCapability, VaneModule, VaneModuleInfo, VaneSdkInfo, VANE_SDK_VERSION};
pub use render::{
    render_html_offline, render_html_with_storage, VFormField, VInlineSpan, VRenderBlock,
    VRenderDocument, VRenderPipeline,
};
pub use shield::{
    ShieldCategory, ShieldDecision, ShieldMode, SiteShieldStats, VShieldTrie, VaneShieldEngine,
    BUILTIN_AD_DOMAINS, BUILTIN_POPUP_DOMAINS, BUILTIN_TRACKER_DOMAINS,
};

/// Encodes `(name, value)` pairs as `application/x-www-form-urlencoded`.
pub fn url_form_encode_pairs<I>(pairs: I) -> String
where
    I: IntoIterator<Item = (String, String)>,
{
    let mut ser = url::form_urlencoded::Serializer::new(String::new());
    for (k, v) in pairs {
        ser.append_pair(&k, &v);
    }
    ser.finish()
}
