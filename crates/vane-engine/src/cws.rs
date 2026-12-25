//! Chrome Web Store CRX3 installer and featured extension catalog.
//! Downloads standard `.crx` packages directly from Google's update endpoint,
//! strips the CRX2/CRX3 header down to the embedded ZIP payload, extracts into
//! Vane's `extensions/` directory, and validates `manifest.json`.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;

#[derive(Debug, Clone)]
pub struct FeaturedExtension {
    pub id: &'static str,
    pub name: &'static str,
    pub folder_name: &'static str,
    pub summary: &'static str,
    pub category: &'static str,
    pub is_official: bool,
}

pub const UBLOCK_LITE_CWS_ID: &str = "ddkjiahejlhfcafbddmgiahcphecmpfh";

pub const CWS_FEATURED_EXTENSIONS: &[FeaturedExtension] = &[
    FeaturedExtension {
        id: UBLOCK_LITE_CWS_ID,
        name: "uBlock Origin Lite",
        folder_name: "ublock-origin-lite",
        summary: "Official default MV3 content & ad blocker with declarative filter lists.",
        category: "Privacy",
        is_official: true,
    },
    FeaturedExtension {
        id: "eimadpbcbfnmbkopoojfekhnkhdbieeh",
        name: "Dark Reader",
        folder_name: "dark-reader",
        summary: "Adaptive dark mode for every website with brightness and contrast controls.",
        category: "Appearance",
        is_official: false,
    },
    FeaturedExtension {
        id: "nngceckbapebfimnlniiiahkandclblb",
        name: "Bitwarden",
        folder_name: "bitwarden",
        summary: "Open-source password manager and passkey autofill across devices.",
        category: "Security",
        is_official: false,
    },
    FeaturedExtension {
        id: "mnjggcdmjocbbbhaepdhchncahnbgone",
        name: "SponsorBlock",
        folder_name: "sponsorblock",
        summary: "Automatically skips sponsor segments, intros, and outros on YouTube.",
        category: "Media",
        is_official: false,
    },
    FeaturedExtension {
        id: "gebbhagfogifgggkldgodflihgfeippi",
        name: "Return YouTube Dislike",
        folder_name: "return-youtube-dislike",
        summary: "Restores community dislike counts on YouTube videos.",
        category: "Media",
        is_official: false,
    },
    FeaturedExtension {
        id: "pkehgijcmpdhfbdbbnkijodmdjhbjlgp",
        name: "Privacy Badger",
        folder_name: "privacy-badger",
        summary: "Automatically learns to block invisible third-party trackers.",
        category: "Privacy",
        is_official: false,
    },
];

#[derive(Debug, Clone)]
pub struct CwsInstallEvent {
    pub extension_id: String,
    pub display_name: String,
    pub version: Option<String>,
    pub success: bool,
    pub finished: bool,
    pub progress_pct: u8,
    pub message: String,
}

fn is_valid_cws_id(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| (b'a'..=b'p').contains(&b))
}

/// Extracts a 32-character Chrome Web Store extension ID (`a`..=`p`) from either
/// a raw ID or a full Chrome Web Store URL.
pub fn parse_cws_extension_id(input: &str) -> Option<String> {
    let trimmed = input.trim().to_ascii_lowercase();
    if is_valid_cws_id(&trimmed) {
        return Some(trimmed);
    }
    let clean = trimmed
        .split('?')
        .next()
        .unwrap_or(&trimmed)
        .split('#')
        .next()
        .unwrap_or(&trimmed);
    for seg in clean.split('/').rev() {
        if is_valid_cws_id(seg) {
            return Some(seg.to_string());
        }
    }
    None
}

/// Strips the CRX2 or CRX3 binary header and returns a slice starting at the
/// embedded ZIP archive (`PK\x03\x04`).
pub fn strip_crx_header_to_zip(crx: &[u8]) -> Result<&[u8], String> {
    if crx.len() < 16 {
        return Err("Downloaded extension package is too small.".to_string());
    }
    if &crx[0..4] == b"Cr24" {
        let version = u32::from_le_bytes([crx[4], crx[5], crx[6], crx[7]]);
        if version == 3 {
            let header_len = u32::from_le_bytes([crx[8], crx[9], crx[10], crx[11]]) as usize;
            let zip_start = 12usize.saturating_add(header_len);
            if zip_start + 4 <= crx.len() && &crx[zip_start..zip_start + 4] == b"PK\x03\x04" {
                return Ok(&crx[zip_start..]);
            }
        } else if version == 2 {
            let pubkey_len = u32::from_le_bytes([crx[8], crx[9], crx[10], crx[11]]) as usize;
            let sig_len = u32::from_le_bytes([crx[12], crx[13], crx[14], crx[15]]) as usize;
            let zip_start = 16usize
                .saturating_add(pubkey_len)
                .saturating_add(sig_len);
            if zip_start + 4 <= crx.len() && &crx[zip_start..zip_start + 4] == b"PK\x03\x04" {
                return Ok(&crx[zip_start..]);
            }
        }
    }
    if let Some(pos) = crx.windows(4).position(|w| w == b"PK\x03\x04") {
        return Ok(&crx[pos..]);
    }
    Err("Package does not contain a valid ZIP archive.".to_string())
}

pub struct CwsInstallRequest {
    pub extension_id: String,
    pub display_name: String,
    pub target_dir_name: Option<String>,
}

pub struct CwsInstaller {
    tx: Sender<CwsInstallRequest>,
    rx: Receiver<CwsInstallEvent>,
}

impl CwsInstaller {
    pub fn new(extensions_dir: PathBuf, repaint: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<CwsInstallRequest>();
        let (res_tx, res_rx) = mpsc::channel::<CwsInstallEvent>();

        thread::spawn(move || {
            while let Ok(req) = req_rx.recv() {
                let ev = install_cws_package(&extensions_dir, &req, &res_tx, &repaint);
                if res_tx.send(ev).is_ok() {
                    (repaint)();
                }
            }
        });

        Self {
            tx: req_tx,
            rx: res_rx,
        }
    }

    pub fn install(&self, input_or_id: &str, display_name: Option<&str>) -> Result<String, String> {
        let id = parse_cws_extension_id(input_or_id).ok_or_else(|| {
            "Enter a valid Chrome Web Store URL or 32-letter extension ID.".to_string()
        })?;
        let featured = CWS_FEATURED_EXTENSIONS.iter().find(|f| f.id == id);
        let name = display_name
            .map(|s| s.to_string())
            .or_else(|| featured.map(|f| f.name.to_string()))
            .unwrap_or_else(|| format!("Extension {}", &id[..8]));
        let target_dir_name = featured.map(|f| f.folder_name.to_string());
        let _ = self.tx.send(CwsInstallRequest {
            extension_id: id.clone(),
            display_name: name,
            target_dir_name,
        });
        Ok(id)
    }

    pub fn update_ublock_lite(&self) {
        let _ = self.install(UBLOCK_LITE_CWS_ID, Some("uBlock Origin Lite"));
    }

    pub fn poll(&self) -> Vec<CwsInstallEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            out.push(ev);
        }
        out
    }
}

fn install_cws_package(
    extensions_dir: &Path,
    req: &CwsInstallRequest,
    progress_tx: &Sender<CwsInstallEvent>,
    repaint: &Arc<dyn Fn() + Send + Sync>,
) -> CwsInstallEvent {
    let emit = |pct: u8, msg: String| {
        let _ = progress_tx.send(CwsInstallEvent {
            extension_id: req.extension_id.clone(),
            display_name: req.display_name.clone(),
            version: None,
            success: false,
            finished: false,
            progress_pct: pct,
            message: msg,
        });
        (repaint)();
    };
    let fail = |msg: String| CwsInstallEvent {
        extension_id: req.extension_id.clone(),
        display_name: req.display_name.clone(),
        version: None,
        success: false,
        finished: true,
        progress_pct: 100,
        message: msg,
    };

    emit(15, format!("Connecting to Chrome Web Store for {}...", req.display_name));

    let crx_urls = [
        format!(
            "https://clients2.google.com/service/update2/crx?response=redirect&prod=chromecrx&prodchannel=stable&os=win&arch=x64&os_arch=x64&nacl_arch=x86-64&prodversion=134.0.6998.89&acceptformat=crx2,crx3&x=id%3D{}%26installsource%3Dondemand%26uc",
            req.extension_id
        ),
        format!(
            "https://clients2.google.com/service/update2/crx?response=redirect&prod=chromiumcrx&prodchannel=unknown&os=win&arch=x64&os_arch=x64&nacl_arch=x86-64&prodversion=134.0.6998.89&acceptformat=crx2,crx3&x=id%3D{}%26installsource%3Dondemand%26uc",
            req.extension_id
        ),
    ];
    let mut last_err = String::from("Unknown download error");
    let mut downloaded = None;
    for url in &crx_urls {
        match download_https_with_redirects(url, 6, 48 * 1024 * 1024) {
            Ok(b) if !b.is_empty() => {
                downloaded = Some(b);
                break;
            }
            Ok(_) => {
                last_err = "Chrome Web Store returned an empty package (HTTP 204).".to_string();
            }
            Err(e) => {
                last_err = e;
            }
        }
    }
    let bytes = match downloaded {
        Some(b) => b,
        None => return fail(format!("{} download failed: {last_err}", req.display_name)),
    };

    emit(48, format!("Downloaded {} ({} KB) — unpacking CRX3...", req.display_name, (bytes.len() / 1024).max(1)));
    let zip_slice = match strip_crx_header_to_zip(&bytes) {
        Ok(z) => z,
        Err(e) => return fail(format!("{} package error: {e}", req.display_name)),
    };

    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let temp_root = std::env::temp_dir().join(format!("vane_cws_{}_{}", req.extension_id, stamp));
    let zip_path = temp_root.join("pkg.zip");
    let extract_dir = temp_root.join("extracted");

    if let Err(e) = fs::create_dir_all(&extract_dir) {
        return fail(format!("Temp dir failed: {e}"));
    }
    if let Err(e) = fs::write(&zip_path, zip_slice) {
        let _ = fs::remove_dir_all(&temp_root);
        return fail(format!("Could not write archive: {e}"));
    }

    emit(74, format!("Extracting & sanitizing {} manifest...", req.display_name));
    if let Err(e) = extract_zip_windows(&zip_path, &extract_dir) {
        let _ = fs::remove_dir_all(&temp_root);
        return fail(format!("{} extraction failed: {e}", req.display_name));
    }

    let manifest_path = extract_dir.join("manifest.json");
    let manifest_raw = match fs::read_to_string(&manifest_path) {
        Ok(s) => s,
        Err(_) => {
            let _ = fs::remove_dir_all(&temp_root);
            return fail(format!(
                "{} archive is missing manifest.json.",
                req.display_name
            ));
        }
    };
    let manifest_json: serde_json::Value = match serde_json::from_str(&manifest_raw) {
        Ok(v) => v,
        Err(e) => {
            let _ = fs::remove_dir_all(&temp_root);
            return fail(format!("Invalid manifest.json: {e}"));
        }
    };
    let version = manifest_json
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or("0.0.0")
        .to_string();
    let parsed_name = manifest_json
        .get("name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.starts_with("__MSG_"))
        .map(|s| s.to_string())
        .unwrap_or_else(|| req.display_name.clone());

    sanitize_unpacked_extension(&extract_dir);
    let _ = fs::write(extract_dir.join(".vane_cws_id"), &req.extension_id);
    let folder_name = req
        .target_dir_name
        .clone()
        .unwrap_or_else(|| req.extension_id.clone());
    let dest = extensions_dir.join(&folder_name);
    let _ = fs::create_dir_all(extensions_dir);

    // Replace existing install cleanly (backup old dir in case copy fails)
    let backup = extensions_dir.join(format!(".{folder_name}.bak"));
    let _ = fs::remove_dir_all(&backup);
    if dest.exists() {
        let _ = fs::rename(&dest, &backup);
    }
    if let Err(e) = copy_dir_recursive(&extract_dir, &dest) {
        let _ = fs::remove_dir_all(&dest);
        if backup.exists() {
            let _ = fs::rename(&backup, &dest);
        }
        let _ = fs::remove_dir_all(&temp_root);
        return fail(format!("Install copy failed: {e}"));
    }
    let _ = fs::remove_dir_all(&backup);
    let _ = fs::remove_dir_all(&temp_root);

    CwsInstallEvent {
        extension_id: req.extension_id.clone(),
        display_name: parsed_name.clone(),
        version: Some(version.clone()),
        success: true,
        finished: true,
        progress_pct: 100,
        message: format!("{parsed_name} v{version} installed from Chrome Web Store."),
    }
}

/// Removes `_metadata` and strips Web Store-only manifest keys (`update_url`,
/// `differential_fingerprint`) so Chromium/WebView2 unpacked extension loaders
/// accept the package cleanly without verification errors.
pub fn sanitize_unpacked_extension(ext_dir: &Path) {
    strip_crx_metadata(ext_dir);
    let manifest_path = ext_dir.join("manifest.json");
    if let Ok(raw) = fs::read_to_string(&manifest_path) {
        if let Ok(mut val) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(obj) = val.as_object_mut() {
                let mut changed = false;
                if obj.remove("update_url").is_some() {
                    changed = true;
                }
                if obj.remove("differential_fingerprint").is_some() {
                    changed = true;
                }
                if changed {
                    if let Ok(out) = serde_json::to_string_pretty(&val) {
                        let _ = fs::write(&manifest_path, out);
                    }
                }
            }
        }
    }
}

/// Removes `_metadata` emitted by Chrome Web Store CRX archives so Chromium/WebView2
/// unpacked extension loaders accept the package cleanly without verification errors.
pub fn strip_crx_metadata(ext_dir: &Path) {
    let meta_dir = ext_dir.join("_metadata");
    if meta_dir.exists() {
        let _ = fs::remove_dir_all(&meta_dir);
    }
}

/// Reads the `.vane_cws_id` marker written by Vane when installing from Chrome Web Store.
pub fn read_cws_id_marker(ext_dir: &Path) -> Option<String> {
    let raw = fs::read_to_string(ext_dir.join(".vane_cws_id")).ok()?;
    let trimmed = raw.trim().to_ascii_lowercase();
    if is_valid_cws_id(&trimmed) {
        Some(trimmed)
    } else {
        None
    }
}

/// Safely removes an installed extension folder inside `extensions_dir`.
pub fn uninstall_extension_folder(extensions_dir: &Path, folder_id: &str) -> Result<(), String> {
    let clean = folder_id.trim();
    if clean.is_empty()
        || clean.contains("..")
        || clean.contains('/')
        || clean.contains('\\')
        || clean.contains(':')
    {
        return Err("Invalid extension identifier.".to_string());
    }
    let target = extensions_dir.join(clean);
    if !target.exists() {
        return Err("Extension folder not found.".to_string());
    }
    fs::remove_dir_all(&target).map_err(|e| format!("Could not remove extension: {e}"))
}

#[cfg(windows)]
pub fn prompt_pick_extension_folder() -> Option<PathBuf> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; $d.Description = 'Select Unpacked Extension Folder (containing manifest.json)'; $d.ShowNewFolderButton = $false; if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { Write-Output $d.SelectedPath }";
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-STA", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let chosen = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if chosen.is_empty() {
        None
    } else {
        Some(PathBuf::from(chosen))
    }
}

#[cfg(not(windows))]
pub fn prompt_pick_extension_folder() -> Option<PathBuf> {
    None
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

#[cfg(windows)]
fn extract_zip_windows(zip_path: &Path, dest: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let zip_escaped = zip_path.to_string_lossy().replace('\'', "''");
    let dst_escaped = dest.to_string_lossy().replace('\'', "''");
    let script = format!(
        "Expand-Archive -LiteralPath '{zip_escaped}' -DestinationPath '{dst_escaped}' -Force"
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(if stderr.is_empty() {
            "Expand-Archive returned non-zero status".to_string()
        } else {
            stderr
        })
    }
}

#[cfg(not(windows))]
fn extract_zip_windows(_zip_path: &Path, _dest: &Path) -> Result<(), String> {
    Err("ZIP extraction is currently Windows-only.".to_string())
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

#[cfg(windows)]
fn download_https_with_redirects(
    url_str: &str,
    max_hops: usize,
    max_bytes: usize,
) -> Result<Vec<u8>, String> {
    use core::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT,
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
        WINHTTP_OPTION_REDIRECT_POLICY, WINHTTP_OPTION_REDIRECT_POLICY_NEVER,
        WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_LOCATION, WINHTTP_QUERY_STATUS_CODE,
    };

    let mut current = url_str.to_string();
    for _ in 0..max_hops {
        let parsed = url::Url::parse(&current).map_err(|e| format!("Bad URL: {e}"))?;
        let host = parsed.host_str().ok_or("Missing host")?.to_string();
        let port = parsed.port().unwrap_or(INTERNET_DEFAULT_HTTPS_PORT);
        let mut path = parsed.path().to_string();
        if let Some(q) = parsed.query() {
            path.push('?');
            path.push_str(q);
        }

        let ua = to_wide_null(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/132.0.0.0 Safari/537.36",
        );
        let host_w = to_wide_null(&host);
        let verb_w = to_wide_null("GET");
        let path_w = to_wide_null(&path);

        let mut status_code: u32 = 0;
        let mut location: Option<String> = None;
        let mut body = Vec::new();
        let mut req_ok = false;

        unsafe {
            let session = WinHttpOpen(
                ua.as_ptr(),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                ptr::null(),
                ptr::null(),
                0,
            );
            if session.is_null() {
                return Err("WinHttpOpen failed".to_string());
            }
            let _ = WinHttpSetTimeouts(session, 5000, 6000, 6000, 20000);

            let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
            if !conn.is_null() {
                let req = WinHttpOpenRequest(
                    conn,
                    verb_w.as_ptr(),
                    path_w.as_ptr(),
                    ptr::null(),
                    ptr::null(),
                    ptr::null(),
                    WINHTTP_FLAG_SECURE,
                );
                if !req.is_null() {
                    let redir_policy: u32 = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
                    let _ = WinHttpSetOption(
                        req,
                        WINHTTP_OPTION_REDIRECT_POLICY,
                        &redir_policy as *const u32 as *const core::ffi::c_void,
                        core::mem::size_of::<u32>() as u32,
                    );
                    if WinHttpSendRequest(req, ptr::null(), 0, ptr::null(), 0, 0, 0) != 0
                        && WinHttpReceiveResponse(req, ptr::null_mut()) != 0
                    {
                        req_ok = true;
                        let mut sz = core::mem::size_of::<u32>() as u32;
                        let _ = WinHttpQueryHeaders(
                            req,
                            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                            ptr::null(),
                            &mut status_code as *mut u32 as *mut core::ffi::c_void,
                            &mut sz,
                            ptr::null_mut(),
                        );

                        if matches!(status_code, 301 | 302 | 303 | 307 | 308) {
                            let mut buf = vec![0u16; 2048];
                            let mut byte_len = (buf.len() * 2) as u32;
                            if WinHttpQueryHeaders(
                                req,
                                WINHTTP_QUERY_LOCATION,
                                ptr::null(),
                                buf.as_mut_ptr() as *mut core::ffi::c_void,
                                &mut byte_len,
                                ptr::null_mut(),
                            ) != 0
                            {
                                let u16_len = (byte_len as usize / 2).min(buf.len());
                                location = Some(String::from_utf16_lossy(&buf[..u16_len]));
                            }
                        } else if status_code == 200 {
                            let mut avail: u32 = 0;
                            loop {
                                if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                                    break;
                                }
                                let to_read = avail.min(64 * 1024);
                                let start = body.len();
                                if start + to_read as usize > max_bytes {
                                    req_ok = false;
                                    break;
                                }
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
                                if read == 0 {
                                    break;
                                }
                            }
                        }
                    }
                    WinHttpCloseHandle(req);
                }
                WinHttpCloseHandle(conn);
            }
            WinHttpCloseHandle(session);
        }

        if !req_ok {
            return Err("Network request failed or exceeded size limit.".to_string());
        }
        if let Some(loc) = location {
            let trimmed = loc.trim().trim_end_matches('\0');
            if trimmed.starts_with("https://") || trimmed.starts_with("http://") {
                current = trimmed.to_string();
            } else if let Ok(joined) = parsed.join(trimmed) {
                current = joined.to_string();
            } else {
                return Err("Invalid redirect URL".to_string());
            }
            continue;
        }
        if status_code == 204 {
            return Err("Chrome Web Store returned HTTP 204 (no package for this ID/channel).".to_string());
        }
        if status_code == 200 {
            if body.is_empty() {
                return Err("Chrome Web Store returned an empty response.".to_string());
            }
            return Ok(body);
        }
        return Err(format!("Server returned HTTP {status_code}"));
    }
    Err("Too many redirects".to_string())
}

#[cfg(not(windows))]
fn download_https_with_redirects(
    _url_str: &str,
    _max_hops: usize,
    _max_bytes: usize,
) -> Result<Vec<u8>, String> {
    Err("Chrome Web Store download is currently Windows-only.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_cws_ids_from_raw_and_urls() {
        assert_eq!(
            parse_cws_extension_id("ddkjiahejlhfcafbddmgiahcphecmpfh").as_deref(),
            Some("ddkjiahejlhfcafbddmgiahcphecmpfh")
        );
        assert_eq!(
            parse_cws_extension_id(
                "https://chromewebstore.google.com/detail/ublock-origin-lite/ddkjiahejlhfcafbddmgiahcphecmpfh?hl=en"
            )
            .as_deref(),
            Some("ddkjiahejlhfcafbddmgiahcphecmpfh")
        );
        assert_eq!(
            parse_cws_extension_id(
                "https://chrome.google.com/webstore/detail/dark-reader/eimadpbcbfnmbkopoojfekhnkhdbieeh"
            )
            .as_deref(),
            Some("eimadpbcbfnmbkopoojfekhnkhdbieeh")
        );
        assert!(parse_cws_extension_id("not-an-extension-id").is_none());
    }

    #[test]
    fn strips_crx3_and_crx2_headers_to_zip() {
        // Synthetic CRX3 header + PK\x03\x04
        let mut crx3 = Vec::new();
        crx3.extend_from_slice(b"Cr24");
        crx3.extend_from_slice(&3u32.to_le_bytes());
        crx3.extend_from_slice(&5u32.to_le_bytes());
        crx3.extend_from_slice(&[1, 2, 3, 4, 5]);
        crx3.extend_from_slice(b"PK\x03\x04payload");
        assert_eq!(strip_crx_header_to_zip(&crx3).unwrap(), b"PK\x03\x04payload");

        // Synthetic CRX2 header + PK\x03\x04
        let mut crx2 = Vec::new();
        crx2.extend_from_slice(b"Cr24");
        crx2.extend_from_slice(&2u32.to_le_bytes());
        crx2.extend_from_slice(&4u32.to_le_bytes());
        crx2.extend_from_slice(&2u32.to_le_bytes());
        crx2.extend_from_slice(&[0xAA; 6]);
        crx2.extend_from_slice(b"PK\x03\x04zip2");
        assert_eq!(strip_crx_header_to_zip(&crx2).unwrap(), b"PK\x03\x04zip2");
    }

    #[test]
    fn strips_crx_metadata_folder_cleanly() {
        let root = std::env::temp_dir().join(format!("vane_cws_meta_{}", std::process::id()));
        let meta = root.join("_metadata");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&meta).unwrap();
        fs::write(meta.join("verified_contents.json"), "{}").unwrap();
        fs::write(
            root.join("manifest.json"),
            r#"{"name":"Demo","version":"1.2.3","update_url":"https://clients2.google.com/service/update2/crx","differential_fingerprint":"abc"}"#,
        )
        .unwrap();
        sanitize_unpacked_extension(&root);
        assert!(!meta.exists());
        let cleaned: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(root.join("manifest.json")).unwrap()).unwrap();
        assert!(cleaned.get("update_url").is_none());
        assert!(cleaned.get("differential_fingerprint").is_none());
        assert_eq!(cleaned.get("name").and_then(|v| v.as_str()), Some("Demo"));
        assert_eq!(cleaned.get("version").and_then(|v| v.as_str()), Some("1.2.3"));
        let _ = fs::remove_dir_all(&root);
    }
}
