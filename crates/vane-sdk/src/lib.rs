//! **VaneSDK** — Pure-Rust browser platform SDK powering `VaneOS` -> `vEngine`.
//!
//! Modules:
//! - `net`: Production WinHTTP TLS 1.2/1.3 + HTTP/2 + Gzip/Deflate + Cookies + DoH + LRU cache
//! - `dom`: Pure-Rust `vHTML5` arena DOM builder
//! - `css`: Pure-Rust `vCSS` cascade resolver & color parser
//! - `media`: Pure-Rust PNG + JPEG image decoder
//! - `render`: `vRenderM` rich display list & concurrent pipeline
//! - `plugin`: Official VaneSDK capability manifest & module trait

pub mod css;
pub mod dom;
pub mod media;
pub mod net;
pub mod plugin;
pub mod render;

pub use css::{parse_css_color, parse_stylesheet, resolve_page_theme, resolve_tree_styles, VColor, VCssRule, VStyle, VTextAlign};
pub use dom::{decode_html_entities, parse_html, VDomNode, VHtmlTree, VNodeKind};
pub use media::{decode_image_rgba, VDecodedImage};
pub use net::{VHttpMethod, VNetCache, VNetClient, VNetCookieJar, VNetRequest, VNetResponse};
pub use plugin::{sdk_info, VaneCapability, VaneModule, VaneModuleInfo, VaneSdkInfo, VANE_SDK_VERSION};
pub use render::{
    render_html_offline, VFormField, VInlineSpan, VRenderBlock, VRenderDocument, VRenderPipeline,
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
