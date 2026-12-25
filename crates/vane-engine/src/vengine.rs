use std::path::{Path, PathBuf};
use vane_core::VEngineBackend;

/// Unified host contract for Vane's dual-backend `vEngine` architecture.
/// `WebView2` runs Chromium out of the box on Windows; `ChromiumCef` activates
/// when a standalone CEF (`libcef.dll`) runtime is installed in `runtime/cef/`
/// or configured via `VANE_CEF_DIR`.
pub trait VEngineHost {
    fn backend(&self) -> VEngineBackend;
    fn runtime_version(&self) -> &str;
    fn is_available(&self) -> bool;
}

#[derive(Debug, Clone)]
pub struct VEngineStatus {
    pub configured_backend: VEngineBackend,
    pub active_backend: VEngineBackend,
    pub chromium_version: String,
    pub cef_runtime_dir: PathBuf,
    pub cef_available: bool,
    pub cef_version: Option<String>,
    pub summary: String,
}

pub fn default_cef_runtime_dir(app_root: &Path) -> PathBuf {
    if let Ok(env_dir) = std::env::var("VANE_CEF_DIR") {
        let trimmed = env_dir.trim();
        if !trimmed.is_empty() {
            return PathBuf::from(trimmed);
        }
    }
    app_root.join("runtime").join("cef")
}

fn read_cef_version_hint(cef_dir: &Path) -> Option<String> {
    for candidate in ["CEF_VERSION", "version.txt", "VERSION"] {
        let p = cef_dir.join(candidate);
        if let Ok(text) = std::fs::read_to_string(p) {
            let v = text.trim();
            if !v.is_empty() {
                return Some(v.chars().take(48).collect());
            }
        }
    }
    None
}

pub fn detect_vengine_status(
    app_root: &Path,
    configured: VEngineBackend,
    webview2_version: &str,
) -> VEngineStatus {
    let cef_dir = default_cef_runtime_dir(app_root);
    let libcef = cef_dir.join("libcef.dll");
    let cef_available = libcef.exists();
    let cef_version = if cef_available {
        read_cef_version_hint(&cef_dir).or_else(|| Some("Detected".to_string()))
    } else {
        None
    };

    let (active_backend, summary) = match (configured, cef_available) {
        (VEngineBackend::ChromiumCef, true) => (
            VEngineBackend::ChromiumCef,
            format!(
                "Standalone Chromium (CEF {}) ready at {}. Restart after swapping backend to launch CEF host.",
                cef_version.as_deref().unwrap_or("detected"),
                cef_dir.display()
            ),
        ),
        (VEngineBackend::ChromiumCef, false) => (
            VEngineBackend::WebView2,
            format!(
                "WebView2 Chromium ({webview2_version}) active — fallback because libcef.dll was not found in {}.",
                cef_dir.display()
            ),
        ),
        (VEngineBackend::WebView2, true) => (
            VEngineBackend::WebView2,
            format!(
                "WebView2 Chromium ({webview2_version}) active · Standalone CEF runtime also detected."
            ),
        ),
        (VEngineBackend::WebView2, false) => (
            VEngineBackend::WebView2,
            format!(
                "WebView2 Chromium ({webview2_version}) active · Drop libcef.dll into runtime\\cef\\ to enable standalone CEF."
            ),
        ),
    };

    VEngineStatus {
        configured_backend: configured,
        active_backend,
        chromium_version: webview2_version.to_string(),
        cef_runtime_dir: cef_dir,
        cef_available,
        cef_version,
        summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_missing_and_present_cef_runtime_honestly() {
        let root = std::env::temp_dir().join(format!("vane_vengine_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let st_missing = detect_vengine_status(&root, VEngineBackend::ChromiumCef, "132.0");
        assert!(!st_missing.cef_available);
        assert_eq!(st_missing.active_backend, VEngineBackend::WebView2);
        assert!(st_missing.summary.contains("fallback"));

        let cef_dir = root.join("runtime").join("cef");
        std::fs::create_dir_all(&cef_dir).unwrap();
        std::fs::write(cef_dir.join("libcef.dll"), b"stub").unwrap();
        std::fs::write(cef_dir.join("CEF_VERSION"), "131.3.5").unwrap();

        let st_present = detect_vengine_status(&root, VEngineBackend::ChromiumCef, "132.0");
        assert!(st_present.cef_available);
        assert_eq!(st_present.active_backend, VEngineBackend::ChromiumCef);
        assert_eq!(st_present.cef_version.as_deref(), Some("131.3.5"));

        let _ = std::fs::remove_dir_all(&root);
    }
}
