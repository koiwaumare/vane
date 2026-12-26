//! Official VaneSDK contract, versioning, and module manifest types.
//!
//! Hierarchy: `VaneOS` -> `vEngine` -> `VaneSDK` -> `vModulo`.

pub const VANE_SDK_VERSION: &str = "0.1.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaneCapability {
    Network,
    HtmlDom,
    CssCascade,
    RenderDisplayList,
    ImageDecode,
    Media,
    Audio,
    Security,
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
        layers: &["net", "dom", "css", "media", "render", "plugin"],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sdk_info_exposes_version_and_core_layers() {
        let info = sdk_info();
        assert_eq!(info.sdk_version, "0.1.0");
        assert!(info.layers.contains(&"net"));
        assert!(info.layers.contains(&"dom"));
        assert!(info.layers.contains(&"css"));
        assert!(info.layers.contains(&"media"));
        assert!(info.layers.contains(&"render"));
        assert!(info.layers.contains(&"plugin"));
    }
}
