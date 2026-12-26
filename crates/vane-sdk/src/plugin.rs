//! Official VaneSDK contract, versioning, and module manifest types.
//!
//! Hierarchy: `VaneOS` -> `vEngine` -> `VaneSDK` -> `vModulo`.

pub const VANE_SDK_VERSION: &str = "0.5.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaneCapability {
    Network,
    HtmlDom,
    CssCascade,
    JsRuntime,
    FlexGridLayout,
    RenderDisplayList,
    ImageDecode,
    SvgRaster,
    SpaHydration,
    Media,
    Audio,
    Security,
    Shield,
    Storage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaneModuleInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub capabilities: &'static [VaneCapability],
}

pub trait VaneModule: Send + Sync {
    fn info(&self) -> VaneModuleInfo;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaneSdkInfo {
    pub sdk_version: &'static str,
    pub layers: &'static [&'static str],
}

pub fn sdk_info() -> VaneSdkInfo {
    VaneSdkInfo {
        sdk_version: VANE_SDK_VERSION,
        layers: &["net", "dom", "css", "js", "layout", "media", "hydrate", "render", "shield", "plugin"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sdk_info_exposes_version_and_core_layers() {
        let info = sdk_info();
        assert_eq!(info.sdk_version, "0.5.0");
        for l in ["net", "dom", "css", "js", "layout", "media", "hydrate", "render", "shield", "plugin"] {
            assert!(info.layers.contains(&l), "missing layer {l}");
        }
    }
}
