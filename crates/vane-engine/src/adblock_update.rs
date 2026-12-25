use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdblockUpdateStatus {
    pub installed_version: String,
    pub latest_version: Option<String>,
    pub release_url: String,
    pub download_url: Option<String>,
    pub update_available: bool,
    pub checked_ok: bool,
    pub installed_now: bool,
    pub message: String,
}

impl Default for AdblockUpdateStatus {
    fn default() -> Self {
        Self {
            installed_version: String::new(),
            latest_version: None,
            release_url: "https://github.com/uBlockOrigin/uBOL-home/releases/latest".to_string(),
            download_url: None,
            update_available: false,
            checked_ok: false,
            installed_now: false,
            message: "Not checked yet".to_string(),
        }
    }
}

enum UpdateCommand {
    Check {
        installed_version: String,
        auto_install: bool,
        extensions_dir: Option<PathBuf>,
    },
    InstallNow {
        download_url: String,
        target_version: String,
        extensions_dir: PathBuf,
    },
}

pub struct AdblockUpdateChecker {
    tx: Sender<UpdateCommand>,
    rx: Receiver<AdblockUpdateStatus>,
}

impl AdblockUpdateChecker {
    pub fn new(repaint: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<UpdateCommand>();
        let (res_tx, res_rx) = mpsc::channel::<AdblockUpdateStatus>();

        thread::spawn(move || {
            while let Ok(cmd) = req_rx.recv() {
                let status = match cmd {
                    UpdateCommand::Check {
                        installed_version,
                        auto_install,
                        extensions_dir,
                    } => {
                        let mut st = check_latest_ubol_release(&installed_version);
                        if auto_install && st.update_available {
                            if let (Some(dl), Some(latest), Some(ext_dir)) = (
                                st.download_url.clone(),
                                st.latest_version.clone(),
                                extensions_dir,
                            ) {
                                st = install_ubol_zip(&dl, &latest, &ext_dir, st);
                            }
                        }
                        st
                    }
                    UpdateCommand::InstallNow {
                        download_url,
                        target_version,
                        extensions_dir,
                    } => {
                        let base = AdblockUpdateStatus {
                            installed_version: target_version.clone(),
                            latest_version: Some(target_version.clone()),
                            download_url: Some(download_url.clone()),
                            checked_ok: true,
                            ..Default::default()
                        };
                        install_ubol_zip(&download_url, &target_version, &extensions_dir, base)
                    }
                };
                if res_tx.send(status).is_ok() {
                    (repaint)();
                }
            }
        });

        Self {
            tx: req_tx,
            rx: res_rx,
        }
    }

    pub fn check(&self, installed_version: String) {
        let _ = self.tx.send(UpdateCommand::Check {
            installed_version,
            auto_install: false,
            extensions_dir: None,
        });
    }

    pub fn check_with_auto(
        &self,
        installed_version: String,
        auto_install: bool,
        extensions_dir: PathBuf,
    ) {
        let _ = self.tx.send(UpdateCommand::Check {
            installed_version,
            auto_install,
            extensions_dir: Some(extensions_dir),
        });
    }

    pub fn install_now(
        &self,
        download_url: String,
        target_version: String,
        extensions_dir: PathBuf,
    ) {
        let _ = self.tx.send(UpdateCommand::InstallNow {
            download_url,
            target_version,
            extensions_dir,
        });
    }

    pub fn poll(&self) -> Option<AdblockUpdateStatus> {
        let mut latest = None;
        while let Ok(item) = self.rx.try_recv() {
            latest = Some(item);
        }
        latest
    }
}

fn parse_version_tuple(raw: &str) -> Vec<u32> {
    raw.trim()
        .trim_start_matches(['v', 'V'])
        .split('.')
        .take_while(|p| !p.is_empty())
        .map(|part| {
            let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse::<u32>().unwrap_or(0)
        })
        .collect()
}

pub fn is_newer_version(installed: &str, latest: &str) -> bool {
    let a = parse_version_tuple(installed);
    let b = parse_version_tuple(latest);
    if b.is_empty() || b.iter().all(|&x| x == 0) {
        return false;
    }
    let max_len = a.len().max(b.len());
    for i in 0..max_len {
        let av = *a.get(i).unwrap_or(&0);
        let bv = *b.get(i).unwrap_or(&0);
        if bv > av {
            return true;
        }
        if bv < av {
            return false;
        }
    }
    false
}

pub fn parse_github_release_json(raw: &str, installed_version: &str) -> AdblockUpdateStatus {
    let default_url = "https://github.com/uBlockOrigin/uBOL-home/releases/latest".to_string();
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return AdblockUpdateStatus {
            installed_version: installed_version.to_string(),
            release_url: default_url,
            message: "Unable to parse release feed (offline or rate limited)".to_string(),
            ..Default::default()
        };
    };

    let Some(tag) = val.get("tag_name").and_then(|v| v.as_str()) else {
        return AdblockUpdateStatus {
            installed_version: installed_version.to_string(),
            release_url: default_url,
            message: "Release info unavailable".to_string(),
            ..Default::default()
        };
    };
    let latest = tag.trim().trim_start_matches(['v', 'V']).to_string();
    let release_url = val
        .get("html_url")
        .and_then(|v| v.as_str())
        .filter(|s| s.starts_with("https://"))
        .unwrap_or(&default_url)
        .to_string();

    let mut download_url: Option<String> = None;
    if let Some(assets) = val.get("assets").and_then(|v| v.as_array()) {
        for asset in assets {
            let name = asset
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let dl = asset
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !dl.starts_with("https://") || !name.ends_with(".zip") {
                continue;
            }
            if name.contains("chromium") && name.contains("mv3") {
                download_url = Some(dl.to_string());
                break;
            }
            if name.contains("chromium") || download_url.is_none() {
                download_url = Some(dl.to_string());
            }
        }
    }

    let update_available = is_newer_version(installed_version, &latest);
    let message = if installed_version.trim().is_empty() {
        format!("Latest uBlock Origin Lite: v{latest}")
    } else if update_available {
        format!("Update available: v{latest} (installed v{installed_version})")
    } else {
        format!("Up to date (v{installed_version})")
    };

    AdblockUpdateStatus {
        installed_version: installed_version.to_string(),
        latest_version: Some(latest),
        release_url,
        download_url,
        update_available,
        checked_ok: true,
        installed_now: false,
        message,
    }
}

#[cfg(windows)]
fn install_ubol_zip(
    download_url: &str,
    target_version: &str,
    extensions_dir: &Path,
    mut base: AdblockUpdateStatus,
) -> AdblockUpdateStatus {
    use std::fs;
    use std::process::Command;

    if !download_url.starts_with("https://") {
        base.message = "Refused non-HTTPS update URL".to_string();
        return base;
    }

    let tmp_zip = std::env::temp_dir().join("vane_ubol_update.zip");
    let staging = extensions_dir.join(".ubol-update-staging");
    let target = extensions_dir.join("ublock-origin-lite");
    let _ = fs::remove_file(&tmp_zip);
    let _ = fs::remove_dir_all(&staging);
    let _ = fs::create_dir_all(&staging);

    let url_esc = download_url.replace('\'', "''");
    let zip_esc = tmp_zip.to_string_lossy().replace('\'', "''");
    let stg_esc = staging.to_string_lossy().replace('\'', "''");
    let ps_cmd = format!(
        "$ProgressPreference='SilentlyContinue'; Invoke-WebRequest -Uri '{url_esc}' -OutFile '{zip_esc}' -UseBasicParsing; Expand-Archive -Path '{zip_esc}' -DestinationPath '{stg_esc}' -Force"
    );

    let res = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps_cmd])
        .output();

    let Ok(out) = res else {
        let _ = fs::remove_file(&tmp_zip);
        let _ = fs::remove_dir_all(&staging);
        base.message = "Failed to invoke updater PowerShell".to_string();
        return base;
    };
    if !out.status.success() {
        let _ = fs::remove_file(&tmp_zip);
        let _ = fs::remove_dir_all(&staging);
        base.message = format!("Update download failed (v{target_version})");
        return base;
    }

    // Handle either flat manifest.json or single nested folder inside the archive.
    let extracted_root = if staging.join("manifest.json").exists() {
        Some(staging.clone())
    } else {
        fs::read_dir(&staging)
            .ok()
            .and_then(|rd| {
                rd.filter_map(|e| e.ok().map(|e| e.path()))
                    .find(|p| p.is_dir() && p.join("manifest.json").exists())
            })
    };

    let Some(valid_root) = extracted_root else {
        let _ = fs::remove_file(&tmp_zip);
        let _ = fs::remove_dir_all(&staging);
        base.message = "Downloaded archive missing manifest.json".to_string();
        return base;
    };

    let backup = extensions_dir.join(".ubol-update-backup");
    let _ = fs::remove_dir_all(&backup);
    if target.exists() && fs::rename(&target, &backup).is_err() {
        let _ = fs::remove_file(&tmp_zip);
        let _ = fs::remove_dir_all(&staging);
        base.message = "Could not replace uBlock folder (try closing open pages first)".to_string();
        return base;
    }

    if fs::rename(&valid_root, &target).is_err() {
        if backup.exists() {
            let _ = fs::rename(&backup, &target);
        }
        let _ = fs::remove_file(&tmp_zip);
        let _ = fs::remove_dir_all(&staging);
        base.message = "Failed to move updated uBlock Origin Lite into place".to_string();
        return base;
    }

    let _ = fs::remove_dir_all(&backup);
    let _ = fs::remove_dir_all(&staging);
    let _ = fs::remove_file(&tmp_zip);

    base.installed_version = target_version.to_string();
    base.update_available = false;
    base.installed_now = true;
    base.message = format!("Updated uBlock Origin Lite to v{target_version}");
    base
}

#[cfg(not(windows))]
fn install_ubol_zip(
    _download_url: &str,
    _target_version: &str,
    _extensions_dir: &Path,
    mut base: AdblockUpdateStatus,
) -> AdblockUpdateStatus {
    base.message = "In-app update supported on Windows".to_string();
    base
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

#[cfg(windows)]
fn check_latest_ubol_release(installed_version: &str) -> AdblockUpdateStatus {
    use core::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_FLAG_SECURE,
    };

    let ua = to_wide_null("VaneBrowser/1.1");
    let host_w = to_wide_null("api.github.com");
    let verb_w = to_wide_null("GET");
    let path_w = to_wide_null("/repos/uBlockOrigin/uBOL-home/releases/latest");
    let headers_w = to_wide_null("Accept: application/vnd.github+json\r\n");

    let mut body = Vec::new();
    unsafe {
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if session.is_null() {
            return AdblockUpdateStatus {
                installed_version: installed_version.to_string(),
                message: "Network session failed".to_string(),
                ..Default::default()
            };
        }
        let _ = WinHttpSetTimeouts(session, 3500, 3500, 3500, 4000);

        let conn = WinHttpConnect(session, host_w.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return AdblockUpdateStatus {
                installed_version: installed_version.to_string(),
                message: "Could not reach api.github.com".to_string(),
                ..Default::default()
            };
        }

        let req = WinHttpOpenRequest(
            conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return AdblockUpdateStatus {
                installed_version: installed_version.to_string(),
                message: "Failed to build update request".to_string(),
                ..Default::default()
            };
        }

        let hdr_len = (headers_w.len() - 1) as u32;
        let ok = WinHttpSendRequest(req, headers_w.as_ptr(), hdr_len, ptr::null(), 0, 0, 0) != 0
            && WinHttpReceiveResponse(req, ptr::null_mut()) != 0;

        if ok {
            let mut avail: u32 = 0;
            loop {
                if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                    break;
                }
                let to_read = avail.min(16 * 1024);
                let start = body.len();
                body.resize(start + to_read as usize, 0);
                let mut read: u32 = 0;
                if WinHttpReadData(
                    req,
                    body[start..].as_mut_ptr() as *mut core::ffi::c_void,
                    to_read,
                    &mut read,
                ) == 0
                {
                    body.truncate(start);
                    break;
                }
                body.truncate(start + read as usize);
                if read == 0 || body.len() > 128 * 1024 {
                    break;
                }
            }
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
    }

    if body.is_empty() {
        return AdblockUpdateStatus {
            installed_version: installed_version.to_string(),
            message: "Offline — could not check updates".to_string(),
            ..Default::default()
        };
    }

    let text = String::from_utf8_lossy(&body);
    parse_github_release_json(&text, installed_version)
}

#[cfg(not(windows))]
fn check_latest_ubol_release(installed_version: &str) -> AdblockUpdateStatus {
    AdblockUpdateStatus {
        installed_version: installed_version.to_string(),
        message: "Update check supported on Windows".to_string(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_and_parses_release_assets() {
        assert!(is_newer_version("2025.1201.1", "2026.1201.0"));
        assert!(is_newer_version("1.50.0", "1.50.1"));
        assert!(!is_newer_version("2026.1220.0", "2026.1220.0"));
        assert!(!is_newer_version("2026.1225.0", "2026.1201.0"));

        let raw = r#"{
          "tag_name": "v2026.1225.0",
          "html_url": "https://github.com/uBlockOrigin/uBOL-home/releases/tag/v2026.1225.0",
          "assets": [
            {"name": "uBOLite_2026.1225.0.firefox.signed.xpi", "browser_download_url": "https://github.com/uBlockOrigin/uBOL-home/releases/download/v2026.1225.0/ff.xpi"},
            {"name": "uBOLite_2026.1225.0.chromium.mv3.zip", "browser_download_url": "https://github.com/uBlockOrigin/uBOL-home/releases/download/v2026.1225.0/ubol.chromium.mv3.zip"}
          ]
        }"#;
        let up = parse_github_release_json(raw, "2026.1201.0");
        assert!(up.checked_ok);
        assert!(up.update_available);
        assert_eq!(up.latest_version.as_deref(), Some("2026.1225.0"));
        assert_eq!(
            up.download_url.as_deref(),
            Some("https://github.com/uBlockOrigin/uBOL-home/releases/download/v2026.1225.0/ubol.chromium.mv3.zip")
        );

        let cur = parse_github_release_json(raw, "2026.1225.0");
        assert!(cur.checked_ok);
        assert!(!cur.update_available);
        assert!(cur.message.contains("Up to date"));
    }
}
