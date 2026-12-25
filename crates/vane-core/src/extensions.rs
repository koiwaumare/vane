use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use url::Url;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ContentScriptSpec {
    #[serde(default)]
    pub matches: Vec<String>,
    #[serde(default)]
    pub js: Vec<String>,
    #[serde(default)]
    pub css: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BackgroundSpec {
    #[serde(default)]
    pub service_worker: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActionSpec {
    #[serde(default)]
    pub default_popup: Option<String>,
    #[serde(default)]
    pub default_title: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OptionsUiSpec {
    #[serde(default)]
    pub page: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExtensionManifest {
    pub manifest_version: u8,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub default_locale: Option<String>,
    #[serde(default)]
    pub icons: std::collections::BTreeMap<String, String>,
    #[serde(default)]
    pub options_page: Option<String>,
    #[serde(default)]
    pub options_ui: Option<OptionsUiSpec>,
    #[serde(default)]
    pub permissions: Vec<String>,
    #[serde(default)]
    pub host_permissions: Vec<String>,
    #[serde(default)]
    pub content_scripts: Vec<ContentScriptSpec>,
    #[serde(default)]
    pub background: Option<BackgroundSpec>,
    #[serde(default)]
    pub action: Option<ActionSpec>,
}

impl ExtensionManifest {
    pub fn all_url_patterns(&self) -> Vec<String> {
        let mut out = Vec::new();
        for pattern in &self.host_permissions {
            out.push(pattern.clone());
        }
        for script in &self.content_scripts {
            for pattern in &script.matches {
                out.push(pattern.clone());
            }
        }
        out
    }
}

#[derive(Debug, Clone)]
pub struct LoadedExtension {
    pub id: String,
    pub path: PathBuf,
    pub manifest: ExtensionManifest,
    pub enabled: bool,
}

impl LoadedExtension {
    pub fn matches_url(&self, raw_url: &str) -> bool {
        if !self.enabled {
            return false;
        }
        self.manifest
            .all_url_patterns()
            .iter()
            .any(|pattern| match_chrome_pattern(pattern, raw_url))
    }

    pub fn icon_path(&self) -> Option<PathBuf> {
        let preferred = ["128", "64", "48", "96", "256", "32", "16"];
        for key in preferred {
            if let Some(rel) = self.manifest.icons.get(key) {
                let clean = rel.trim_start_matches("./").trim_start_matches('/');
                let candidate = self.path.join(clean);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
        for rel in self.manifest.icons.values() {
            let clean = rel.trim_start_matches("./").trim_start_matches('/');
            let candidate = self.path.join(clean);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
        None
    }

    pub fn cws_id(&self) -> Option<String> {
        let is_valid = |s: &str| {
            s.len() == 32 && s.bytes().all(|b| matches!(b, b'a'..=b'p'))
        };
        if let Ok(raw) = fs::read_to_string(self.path.join(".vane_cws_id")) {
            let trimmed = raw.trim().to_ascii_lowercase();
            if is_valid(&trimmed) {
                return Some(trimmed);
            }
        }
        let lower_id = self.id.to_ascii_lowercase();
        if is_valid(&lower_id) {
            Some(lower_id)
        } else {
            None
        }
    }

    pub fn has_service_worker(&self) -> bool {
        self.manifest
            .background
            .as_ref()
            .and_then(|b| b.service_worker.as_ref())
            .is_some()
    }

    pub fn options_rel_path(&self) -> Option<&str> {
        self.manifest
            .options_page
            .as_deref()
            .or_else(|| self.manifest.options_ui.as_ref().and_then(|o| o.page.as_deref()))
    }
}

#[derive(Debug, Clone)]
pub struct ExtensionError {
    pub folder: String,
    pub message: String,
}

pub fn scan_extensions_dir(
    root: &Path,
    disabled_ids: &BTreeSet<String>,
) -> (Vec<LoadedExtension>, Vec<ExtensionError>) {
    let mut loaded = Vec::new();
    let mut errors = Vec::new();

    if !root.exists() {
        return (loaded, errors);
    }

    let entries = match fs::read_dir(root) {
        Ok(e) => e,
        Err(err) => {
            errors.push(ExtensionError {
                folder: root.display().to_string(),
                message: format!("Cannot read extensions folder: {err}"),
            });
            return (loaded, errors);
        }
    };

    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();

    for dir in dirs {
        let folder_name = dir
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string());
        let manifest_path = dir.join("manifest.json");
        if !manifest_path.exists() {
            continue;
        }

        let raw = match fs::read_to_string(&manifest_path) {
            Ok(content) => content,
            Err(err) => {
                errors.push(ExtensionError {
                    folder: folder_name,
                    message: format!("Failed to read manifest.json: {err}"),
                });
                continue;
            }
        };

        let mut manifest: ExtensionManifest = match serde_json::from_str(&raw) {
            Ok(m) => m,
            Err(err) => {
                errors.push(ExtensionError {
                    folder: folder_name,
                    message: format!("Invalid manifest.json: {err}"),
                });
                continue;
            }
        };

        if manifest.manifest_version != 2 && manifest.manifest_version != 3 {
            errors.push(ExtensionError {
                folder: folder_name,
                message: format!(
                    "Unsupported manifest_version {} (expected 2 or 3).",
                    manifest.manifest_version
                ),
            });
            continue;
        }

        resolve_manifest_i18n(&dir, &mut manifest);

        let enabled = !disabled_ids.contains(&folder_name);
        loaded.push(LoadedExtension {
            id: folder_name,
            path: dir,
            manifest,
            enabled,
        });
    }

    (loaded, errors)
}

fn load_locale_messages(ext_dir: &Path, locale: &str) -> Option<serde_json::Map<String, serde_json::Value>> {
    let path = ext_dir.join("_locales").join(locale).join("messages.json");
    let raw = fs::read_to_string(path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    val.as_object().cloned()
}

fn resolve_msg_string(
    input: &str,
    messages: &serde_json::Map<String, serde_json::Value>,
) -> String {
    let trimmed = input.trim();
    if let Some(inner) = trimmed.strip_prefix("__MSG_").and_then(|s| s.strip_suffix("__")) {
        let key_lower = inner.to_ascii_lowercase();
        for (k, v) in messages {
            if k.to_ascii_lowercase() == key_lower {
                if let Some(msg) = v.get("message").and_then(|m| m.as_str()) {
                    if !msg.is_empty() {
                        return msg.to_string();
                    }
                }
            }
        }
    }
    input.to_string()
}

fn resolve_manifest_i18n(ext_dir: &Path, manifest: &mut ExtensionManifest) {
    let needs_name = manifest.name.trim().starts_with("__MSG_");
    let needs_desc = manifest.description.trim().starts_with("__MSG_");
    if !needs_name && !needs_desc {
        return;
    }
    let messages = manifest
        .default_locale
        .as_deref()
        .and_then(|loc| load_locale_messages(ext_dir, loc))
        .or_else(|| load_locale_messages(ext_dir, "en"));
    let Some(msgs) = messages else {
        return;
    };
    if needs_name {
        manifest.name = resolve_msg_string(&manifest.name, &msgs);
    }
    if needs_desc {
        manifest.description = resolve_msg_string(&manifest.description, &msgs);
    }
}

/// Implements Chromium match pattern rules (`<all_urls>`, `scheme://host/path`).
pub fn match_chrome_pattern(pattern: &str, raw_url: &str) -> bool {
    let parsed = match Url::parse(raw_url) {
        Ok(u) => u,
        Err(_) => return false,
    };
    let scheme = parsed.scheme();
    if pattern == "<all_urls>" {
        return matches!(scheme, "http" | "https" | "file" | "ftp");
    }

    let (pat_scheme, rest) = match pattern.split_once("://") {
        Some(pair) => pair,
        None => return false,
    };
    let scheme_ok = if pat_scheme == "*" {
        scheme == "http" || scheme == "https"
    } else {
        pat_scheme.eq_ignore_ascii_case(scheme)
    };
    if !scheme_ok {
        return false;
    }

    let (pat_host, pat_path) = match rest.split_once('/') {
        Some((h, p)) => (h, format!("/{p}")),
        None => return false,
    };

    let host = parsed.host_str().unwrap_or("");
    let host_ok = if pat_host == "*" {
        true
    } else if let Some(suffix) = pat_host.strip_prefix("*.") {
        let low_host = host.to_ascii_lowercase();
        let low_suffix = suffix.to_ascii_lowercase();
        low_host == low_suffix || low_host.ends_with(&format!(".{low_suffix}"))
    } else {
        host.eq_ignore_ascii_case(pat_host)
    };
    if !host_ok {
        return false;
    }

    let target_path = if let Some(q) = parsed.query() {
        format!("{}?{}", parsed.path(), q)
    } else {
        parsed.path().to_string()
    };
    wildcard_match(&pat_path, &target_path)
}

fn wildcard_match(pattern: &str, text: &str) -> bool {
    let p: Vec<char> = pattern.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_idx, mut match_idx) = (None, 0usize);

    while ti < t.len() {
        if pi < p.len() && p[pi] == t[ti] {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_idx = Some(pi);
            match_idx = ti;
            pi += 1;
        } else if let Some(si) = star_idx {
            pi = si + 1;
            match_idx += 1;
            ti = match_idx;
        } else {
            return false;
        }
    }

    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_chrome_url_patterns() {
        assert!(match_chrome_pattern("<all_urls>", "https://example.com/a"));
        assert!(!match_chrome_pattern("<all_urls>", "about:blank"));
        assert!(match_chrome_pattern(
            "https://example.com/*",
            "https://example.com/hello"
        ));
        assert!(!match_chrome_pattern(
            "https://example.com/*",
            "http://example.com/hello"
        ));
        assert!(match_chrome_pattern(
            "*://*.github.com/*",
            "https://api.github.com/repos"
        ));
        assert!(match_chrome_pattern(
            "*://*.github.com/*",
            "https://github.com/servo/servo"
        ));
        assert!(!match_chrome_pattern(
            "*://*.github.com/*",
            "https://notgithub.com/"
        ));
    }

    #[test]
    fn parses_mv3_manifest_and_reports_invalid_json() {
        let dir = std::env::temp_dir().join(format!(
            "vane_ext_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        let good = dir.join("sample-mv3");
        let bad = dir.join("broken-ext");
        fs::create_dir_all(&good).unwrap();
        fs::create_dir_all(&bad).unwrap();

        fs::write(
            good.join("manifest.json"),
            r#"{
                "manifest_version": 3,
                "name": "Sample Badge",
                "version": "1.0.0",
                "content_scripts": [
                    { "matches": ["https://example.com/*"], "js": ["content.js"] }
                ]
            }"#,
        )
        .unwrap();
        fs::write(bad.join("manifest.json"), "{broken json").unwrap();

        let (exts, errs) = scan_extensions_dir(&dir, &BTreeSet::new());
        assert_eq!(exts.len(), 1);
        assert_eq!(errs.len(), 1);
        assert!(exts[0].matches_url("https://example.com/page"));
        assert!(!exts[0].matches_url("https://rust-lang.org/"));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolves_chrome_i18n_msg_placeholders() {
        let dir = std::env::temp_dir().join(format!("vane_ext_i18n_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let ext = dir.join("ublock-origin-lite");
        let en = ext.join("_locales").join("en");
        fs::create_dir_all(&en).unwrap();
        fs::write(
            ext.join("manifest.json"),
            r#"{
                "manifest_version": 3,
                "name": "__MSG_extName__",
                "description": "__MSG_extShortDesc__",
                "default_locale": "en",
                "version": "1.0.0"
            }"#,
        )
        .unwrap();
        fs::write(
            en.join("messages.json"),
            r#"{
                "extName": { "message": "uBlock Origin Lite" },
                "extShortDesc": { "message": "An efficient content blocker." }
            }"#,
        )
        .unwrap();
        let (exts, errs) = scan_extensions_dir(&dir, &BTreeSet::new());
        assert!(errs.is_empty());
        assert_eq!(exts.len(), 1);
        assert_eq!(exts[0].manifest.name, "uBlock Origin Lite");
        assert_eq!(exts[0].manifest.description, "An efficient content blocker.");
        let _ = fs::remove_dir_all(&dir);
    }
}
