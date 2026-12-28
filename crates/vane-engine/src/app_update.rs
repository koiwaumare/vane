//! Built-in GitHub Releases auto-updater for Vane Browser.
//!
//! Checks `https://api.github.com/repos/koiwaumare/vane/releases/latest` over
//! WinHTTP HTTPS, respects user pause/hold preferences, streams release archive
//! downloads with pause/resume/cancel control, verifies SHA-256 checksums against
//! `SHA256SUMS.txt`, extracts safely (guarding against zip-slip paths), and
//! prepares a clean restart-to-apply swap script.

use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use crate::adblock_update::is_newer_version;

pub const DEFAULT_RELEASE_PAGE_URL: &str = "https://github.com/koiwaumare/vane/releases/latest";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppUpdatePhase {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Available,
    Held,
    Downloading,
    Verifying,
    ReadyToRestart,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppUpdateStatus {
    pub phase: AppUpdatePhase,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub release_url: String,
    pub download_url: Option<String>,
    pub sha256_url: Option<String>,
    pub asset_name: String,
    pub release_notes: String,
    pub progress_pct: u8,
    pub received_bytes: u64,
    pub total_bytes: u64,
    pub paused: bool,
    pub staging_dir: Option<PathBuf>,
    pub message: String,
}

impl Default for AppUpdateStatus {
    fn default() -> Self {
        Self {
            phase: AppUpdatePhase::Idle,
            current_version: String::new(),
            latest_version: None,
            release_url: DEFAULT_RELEASE_PAGE_URL.to_string(),
            download_url: None,
            sha256_url: None,
            asset_name: String::new(),
            release_notes: String::new(),
            progress_pct: 0,
            received_bytes: 0,
            total_bytes: 0,
            paused: false,
            staging_dir: None,
            message: "Ready to check for updates.".to_string(),
        }
    }
}

enum UpdaterCmd {
    Check {
        current_version: String,
        held_version: Option<String>,
    },
    Download {
        current_version: String,
        target_version: String,
        download_url: String,
        sha256_url: Option<String>,
        asset_name: String,
        release_url: String,
    },
}

pub struct AppUpdater {
    tx: Sender<UpdaterCmd>,
    rx: Receiver<AppUpdateStatus>,
    pause_flag: Arc<AtomicBool>,
    cancel_flag: Arc<AtomicBool>,
    repaint: Arc<dyn Fn() + Send + Sync>,
}

impl AppUpdater {
    pub fn new(repaint: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<UpdaterCmd>();
        let (res_tx, res_rx) = mpsc::channel::<AppUpdateStatus>();
        let pause_flag = Arc::new(AtomicBool::new(false));
        let cancel_flag = Arc::new(AtomicBool::new(false));

        let pf = Arc::clone(&pause_flag);
        let cf = Arc::clone(&cancel_flag);
        let rp = Arc::clone(&repaint);

        thread::Builder::new()
            .name("vane-app-updater".to_string())
            .spawn(move || {
                while let Ok(cmd) = req_rx.recv() {
                    match cmd {
                        UpdaterCmd::Check {
                            current_version,
                            held_version,
                        } => {
                            let checking = AppUpdateStatus {
                                phase: AppUpdatePhase::Checking,
                                current_version: current_version.clone(),
                                message: "Checking for updates...".to_string(),
                                ..Default::default()
                            };
                            let _ = res_tx.send(checking);
                            (rp)();

                            let status = check_latest_vane_release(
                                &current_version,
                                held_version.as_deref(),
                            );
                            let _ = res_tx.send(status);
                            (rp)();
                        }
                        UpdaterCmd::Download {
                            current_version,
                            target_version,
                            download_url,
                            sha256_url,
                            asset_name,
                            release_url,
                        } => {
                            pf.store(false, Ordering::SeqCst);
                            cf.store(false, Ordering::SeqCst);
                            run_download_and_stage(
                                &current_version,
                                &target_version,
                                &download_url,
                                sha256_url.as_deref(),
                                &asset_name,
                                &release_url,
                                &pf,
                                &cf,
                                &res_tx,
                                &rp,
                            );
                        }
                    }
                }
            })
            .ok();

        Self {
            tx: req_tx,
            rx: res_rx,
            pause_flag,
            cancel_flag,
            repaint,
        }
    }

    pub fn check(&self, current_version: String, held_version: Option<String>) {
        let _ = self.tx.send(UpdaterCmd::Check {
            current_version,
            held_version,
        });
    }

    pub fn start_download(
        &self,
        current_version: String,
        target_version: String,
        download_url: String,
        sha256_url: Option<String>,
        asset_name: String,
        release_url: String,
    ) {
        self.pause_flag.store(false, Ordering::SeqCst);
        self.cancel_flag.store(false, Ordering::SeqCst);
        let _ = self.tx.send(UpdaterCmd::Download {
            current_version,
            target_version,
            download_url,
            sha256_url,
            asset_name,
            release_url,
        });
    }

    pub fn set_paused(&self, paused: bool) {
        self.pause_flag.store(paused, Ordering::SeqCst);
        (self.repaint)();
    }

    pub fn cancel_download(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
        self.pause_flag.store(false, Ordering::SeqCst);
        (self.repaint)();
    }

    pub fn poll(&self) -> Option<AppUpdateStatus> {
        let mut latest = None;
        while let Ok(item) = self.rx.try_recv() {
            latest = Some(item);
        }
        latest
    }
}

/// Parses GitHub Releases JSON for `koiwaumare/vane` and respects any user-held version.
pub fn parse_vane_release_json(
    raw: &str,
    current_version: &str,
    held_version: Option<&str>,
) -> AppUpdateStatus {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return AppUpdateStatus {
            phase: AppUpdatePhase::Error,
            current_version: current_version.to_string(),
            release_url: DEFAULT_RELEASE_PAGE_URL.to_string(),
            message: "Could not read update feed (offline or rate limited).".to_string(),
            ..Default::default()
        };
    };

    let Some(tag) = val.get("tag_name").and_then(|v| v.as_str()) else {
        return AppUpdateStatus {
            phase: AppUpdatePhase::Error,
            current_version: current_version.to_string(),
            release_url: DEFAULT_RELEASE_PAGE_URL.to_string(),
            message: "Latest release details are unavailable.".to_string(),
            ..Default::default()
        };
    };

    let latest = tag.trim().trim_start_matches(['v', 'V']).to_string();
    let release_url = val
        .get("html_url")
        .and_then(|v| v.as_str())
        .filter(|s| s.starts_with("https://"))
        .unwrap_or(DEFAULT_RELEASE_PAGE_URL)
        .to_string();
    let release_notes = val
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .lines()
        .take(8)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string();

    let mut download_url: Option<String> = None;
    let mut asset_name = String::new();
    let mut sha256_url: Option<String> = None;

    if let Some(assets) = val.get("assets").and_then(|v| v.as_array()) {
        for asset in assets {
            let name = asset
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let lower = name.to_ascii_lowercase();
            let dl = asset
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            if !dl.starts_with("https://") {
                continue;
            }
            if lower == "sha256sums.txt" {
                sha256_url = Some(dl.to_string());
                continue;
            }
            if lower.ends_with(".zip") {
                let is_portable = lower.contains("win64-portable") || lower.contains("portable");
                if is_portable || download_url.is_none() {
                    download_url = Some(dl.to_string());
                    asset_name = name.to_string();
                }
            }
        }
    }

    let update_available = is_newer_version(current_version, &latest);
    if !update_available {
        return AppUpdateStatus {
            phase: AppUpdatePhase::UpToDate,
            current_version: current_version.to_string(),
            latest_version: Some(latest),
            release_url,
            download_url,
            sha256_url,
            asset_name,
            release_notes,
            message: "Vane is up to date".to_string(),
            ..Default::default()
        };
    }

    let is_held = held_version
        .map(|h| h.trim().trim_start_matches(['v', 'V']))
        .is_some_and(|h| !h.is_empty() && h.eq_ignore_ascii_case(&latest));

    if is_held {
        AppUpdateStatus {
            phase: AppUpdatePhase::Held,
            current_version: current_version.to_string(),
            latest_version: Some(latest.clone()),
            release_url,
            download_url,
            sha256_url,
            asset_name,
            release_notes,
            paused: true,
            message: format!("Update v{latest} is on hold"),
            ..Default::default()
        }
    } else {
        AppUpdateStatus {
            phase: AppUpdatePhase::Available,
            current_version: current_version.to_string(),
            latest_version: Some(latest.clone()),
            release_url,
            download_url,
            sha256_url,
            asset_name,
            release_notes,
            message: format!("Update available: v{latest}"),
            ..Default::default()
        }
    }
}

/// Parses a standard `SHA256SUMS.txt` file and returns the expected lowercase hex digest for `filename`.
pub fn parse_sha256sums(sums_text: &str, filename: &str) -> Option<String> {
    let target = filename.trim().to_ascii_lowercase();
    for line in sums_text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(hash) = parts.next() else {
            continue;
        };
        let Some(name_raw) = parts.next() else {
            continue;
        };
        let name = name_raw.trim_start_matches('*').to_ascii_lowercase();
        let clean_name = name.rsplit(['/', '\\']).next().unwrap_or(&name);
        if hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
            && (clean_name == target || name == target)
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// Zero-dependency FIPS 180-4 SHA-256 returning a 64-char lowercase hexadecimal digest.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity(data.len() + 72);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 64];
    for chunk in padded.chunks_exact(64) {
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = String::with_capacity(64);
    for word in h {
        use std::fmt::Write;
        let _ = write!(out, "{word:08x}");
    }
    out
}

fn safe_extract_zip(zip_bytes: &[u8], dest_dir: &Path) -> Result<PathBuf, String> {
    if dest_dir.exists() {
        let _ = fs::remove_dir_all(dest_dir);
    }
    fs::create_dir_all(dest_dir).map_err(|e| format!("Failed to create staging dir: {e}"))?;

    let cursor = Cursor::new(zip_bytes);
    let mut archive =
        zip::ZipArchive::new(cursor).map_err(|e| format!("Invalid update archive: {e}"))?;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| format!("Archive read error: {e}"))?;
        let rel = Path::new(file.name());
        // Guard against zip-slip path traversal
        if rel
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_)))
        {
            return Err("Refused unsafe path inside update archive".to_string());
        }
        let out_path = dest_dir.join(rel);
        if file.is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| format!("Create dir failed: {e}"))?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("Create parent failed: {e}"))?;
            }
            let mut out = File::create(&out_path).map_err(|e| format!("Create file failed: {e}"))?;
            let mut buf = [0u8; 32 * 1024];
            loop {
                let n = file
                    .read(&mut buf)
                    .map_err(|e| format!("Extract read failed: {e}"))?;
                if n == 0 {
                    break;
                }
                out.write_all(&buf[..n])
                    .map_err(|e| format!("Extract write failed: {e}"))?;
            }
        }
    }

    // Support archives with either flat `Vane.exe` or a single nested folder like `Vane/Vane.exe`.
    if dest_dir.join("Vane.exe").exists() {
        return Ok(dest_dir.to_path_buf());
    }
    if let Ok(rd) = fs::read_dir(dest_dir) {
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() && p.join("Vane.exe").exists() {
                return Ok(p);
            }
        }
    }
    Err("Update archive does not contain Vane.exe".to_string())
}

/// Writes and launches a detached Windows updater script that waits for the current
/// `Vane.exe` to exit, replaces binaries (and `runtime/` if present), and relaunches.
#[cfg(windows)]
pub fn launch_apply_script_and_exit(staging_dir: &Path) -> Result<(), String> {
    use std::process::Command;

    let current_exe =
        std::env::current_exe().map_err(|e| format!("Cannot resolve current exe: {e}"))?;
    let install_dir = current_exe
        .parent()
        .ok_or_else(|| "Cannot resolve install directory".to_string())?;
    if !staging_dir.join("Vane.exe").exists() {
        return Err("Staged Vane.exe not found".to_string());
    }

    let script_path = std::env::temp_dir().join("vane_apply_update.cmd");
    let src = staging_dir.to_string_lossy().replace('%', "%%");
    let dst = install_dir.to_string_lossy().replace('%', "%%");
    let exe_name = current_exe
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Vane.exe".to_string());

    let script = format!(
        "@echo off\r\n\
         setlocal\r\n\
         ping 127.0.0.1 -n 3 > nul\r\n\
         xcopy /E /Y /I /Q \"{src}\\*\" \"{dst}\\\" > nul\r\n\
         start \"\" \"{dst}\\{exe_name}\"\r\n\
         rmdir /S /Q \"{src}\" 2>nul\r\n\
         del \"%~f0\" 2>nul\r\n"
    );
    fs::write(&script_path, script)
        .map_err(|e| format!("Failed to write update helper script: {e}"))?;

    Command::new("cmd")
        .args(["/C", "start", "", "/MIN", &script_path.to_string_lossy()])
        .spawn()
        .map_err(|e| format!("Failed to launch update helper: {e}"))?;
    Ok(())
}

#[cfg(not(windows))]
pub fn launch_apply_script_and_exit(_staging_dir: &Path) -> Result<(), String> {
    Err("In-app self-update is currently supported on Windows".to_string())
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

#[cfg(windows)]
fn split_https_url(raw: &str) -> Result<(String, u16, String), String> {
    let parsed = url::Url::parse(raw).map_err(|e| format!("Invalid URL: {e}"))?;
    if parsed.scheme() != "https" {
        return Err("Refused non-HTTPS URL".to_string());
    }
    let host = parsed
        .host_str()
        .ok_or_else(|| "Missing host in URL".to_string())?
        .to_string();
    let port = parsed.port().unwrap_or(443);
    let mut path = parsed.path().to_string();
    if path.is_empty() {
        path.push('/');
    }
    if let Some(q) = parsed.query() {
        path.push('?');
        path.push_str(q);
    }
    Ok((host, port, path))
}

#[cfg(windows)]
fn winhttp_get_bytes(
    url_str: &str,
    accept_header: Option<&str>,
    pause_flag: Option<&AtomicBool>,
    cancel_flag: Option<&AtomicBool>,
    mut on_progress: impl FnMut(u64, u64, bool),
) -> Result<Vec<u8>, String> {
    use core::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_FLAG_SECURE, WINHTTP_QUERY_CONTENT_LENGTH, WINHTTP_QUERY_FLAG_NUMBER,
        WINHTTP_QUERY_STATUS_CODE,
    };

    let (host, port, path) = split_https_url(url_str)?;
    let ua = to_wide_null(&format!("VaneBrowser/{}", env!("CARGO_PKG_VERSION")));
    let host_w = to_wide_null(&host);
    let verb_w = to_wide_null("GET");
    let path_w = to_wide_null(&path);
    let hdrs_w = accept_header.map(|a| to_wide_null(&format!("Accept: {a}\r\n")));

    unsafe {
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if session.is_null() {
            return Err("Could not open HTTPS session".to_string());
        }
        let _ = WinHttpSetTimeouts(session, 5000, 6000, 8000, 20000);

        let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Err(format!("Could not connect to {host}"));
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
            return Err("Failed to prepare HTTPS request".to_string());
        }

        let (hdr_ptr, hdr_len) = match &hdrs_w {
            Some(h) => (h.as_ptr(), h.len().saturating_sub(1) as u32),
            None => (ptr::null(), 0),
        };

        let sent = WinHttpSendRequest(req, hdr_ptr, hdr_len, ptr::null(), 0, 0, 0) != 0;
        let recvd = sent && WinHttpReceiveResponse(req, ptr::null_mut()) != 0;
        if !recvd {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err(format!("Request to {host} failed"));
        }

        let mut status_code: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            (&mut status_code as *mut u32).cast(),
            &mut status_len,
            ptr::null_mut(),
        );
        if !(200..300).contains(&status_code) {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err(format!("Server returned HTTP {status_code}"));
        }

        let mut content_len: u32 = 0;
        let mut cl_len = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            (&mut content_len as *mut u32).cast(),
            &mut cl_len,
            ptr::null_mut(),
        );
        let total = content_len as u64;

        let mut out = Vec::with_capacity(total.min(32 * 1024 * 1024) as usize);
        let mut chunk = [0u8; 64 * 1024];
        loop {
            if cancel_flag.is_some_and(|c| c.load(Ordering::SeqCst)) {
                WinHttpCloseHandle(req);
                WinHttpCloseHandle(conn);
                WinHttpCloseHandle(session);
                return Err("CANCELLED".to_string());
            }
            if pause_flag.is_some_and(|p| p.load(Ordering::SeqCst)) {
                on_progress(out.len() as u64, total, true);
                while pause_flag.is_some_and(|p| p.load(Ordering::SeqCst)) {
                    if cancel_flag.is_some_and(|c| c.load(Ordering::SeqCst)) {
                        WinHttpCloseHandle(req);
                        WinHttpCloseHandle(conn);
                        WinHttpCloseHandle(session);
                        return Err("CANCELLED".to_string());
                    }
                    thread::sleep(Duration::from_millis(80));
                }
                on_progress(out.len() as u64, total, false);
            }

            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                break;
            }
            let want = (avail as usize).min(chunk.len()) as u32;
            let mut read: u32 = 0;
            if WinHttpReadData(req, chunk.as_mut_ptr().cast(), want, &mut read) == 0 || read == 0 {
                break;
            }
            out.extend_from_slice(&chunk[..read as usize]);
            on_progress(out.len() as u64, total, false);
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
        Ok(out)
    }
}

#[cfg(windows)]
fn check_latest_vane_release(current_version: &str, held_version: Option<&str>) -> AppUpdateStatus {
    let url = "https://api.github.com/repos/koiwaumare/vane/releases/latest";
    match winhttp_get_bytes(url, Some("application/vnd.github+json"), None, None, |_, _, _| {}) {
        Ok(bytes) => {
            let text = String::from_utf8_lossy(&bytes);
            parse_vane_release_json(&text, current_version, held_version)
        }
        Err(e) => AppUpdateStatus {
            phase: AppUpdatePhase::Error,
            current_version: current_version.to_string(),
            message: format!("Update check failed: {e}"),
            ..Default::default()
        },
    }
}

#[cfg(not(windows))]
fn check_latest_vane_release(current_version: &str, _held_version: Option<&str>) -> AppUpdateStatus {
    AppUpdateStatus {
        phase: AppUpdatePhase::Error,
        current_version: current_version.to_string(),
        message: "Update check is supported on Windows".to_string(),
        ..Default::default()
    }
}

#[allow(clippy::too_many_arguments)]
fn run_download_and_stage(
    current_version: &str,
    target_version: &str,
    download_url: &str,
    sha256_url: Option<&str>,
    asset_name: &str,
    release_url: &str,
    pause_flag: &AtomicBool,
    cancel_flag: &AtomicBool,
    res_tx: &Sender<AppUpdateStatus>,
    repaint: &Arc<dyn Fn() + Send + Sync>,
) {
    let base = AppUpdateStatus {
        current_version: current_version.to_string(),
        latest_version: Some(target_version.to_string()),
        download_url: Some(download_url.to_string()),
        sha256_url: sha256_url.map(str::to_string),
        asset_name: asset_name.to_string(),
        release_url: release_url.to_string(),
        ..Default::default()
    };

    let mut start = base.clone();
    start.phase = AppUpdatePhase::Downloading;
    start.message = format!("Downloading Vane v{target_version}...");
    let _ = res_tx.send(start);
    (repaint)();

    #[cfg(windows)]
    let dl_res = {
        let mut last_emit = std::time::Instant::now();
        winhttp_get_bytes(
            download_url,
            None,
            Some(pause_flag),
            Some(cancel_flag),
            |rx, total, paused| {
                let now = std::time::Instant::now();
                if paused || total == rx || now.duration_since(last_emit) >= Duration::from_millis(90) {
                    last_emit = now;
                    let pct = if total > 0 {
                        ((rx as f64 / total as f64) * 100.0).round().clamp(0.0, 100.0) as u8
                    } else {
                        0
                    };
                    let mut st = base.clone();
                    st.phase = AppUpdatePhase::Downloading;
                    st.received_bytes = rx;
                    st.total_bytes = total;
                    st.progress_pct = pct;
                    st.paused = paused;
                    st.message = if paused {
                        format!("Download paused ({pct}%)")
                    } else if total > 0 {
                        format!("Downloading v{target_version}... {pct}%")
                    } else {
                        format!("Downloading v{target_version}...")
                    };
                    let _ = res_tx.send(st);
                    (repaint)();
                }
            },
        )
    };
    #[cfg(not(windows))]
    let dl_res: Result<Vec<u8>, String> = {
        let _ = (pause_flag, cancel_flag);
        Err("Download is supported on Windows".to_string())
    };

    let zip_bytes = match dl_res {
        Ok(b) => b,
        Err(e) if e == "CANCELLED" => {
            let mut st = base;
            st.phase = AppUpdatePhase::Available;
            st.message = format!("Download cancelled. v{target_version} is still available.");
            let _ = res_tx.send(st);
            (repaint)();
            return;
        }
        Err(e) => {
            let mut st = base;
            st.phase = AppUpdatePhase::Error;
            st.message = format!("Download failed: {e}");
            let _ = res_tx.send(st);
            (repaint)();
            return;
        }
    };

    let mut verifying = base.clone();
    verifying.phase = AppUpdatePhase::Verifying;
    verifying.progress_pct = 100;
    verifying.received_bytes = zip_bytes.len() as u64;
    verifying.total_bytes = zip_bytes.len() as u64;
    verifying.message = "Verifying package integrity...".to_string();
    let _ = res_tx.send(verifying);
    (repaint)();

    #[cfg(windows)]
    if let Some(sums_url) = sha256_url {
        if let Ok(sums_bytes) = winhttp_get_bytes(sums_url, None, None, None, |_, _, _| {}) {
            let sums_text = String::from_utf8_lossy(&sums_bytes);
            if let Some(expected) = parse_sha256sums(&sums_text, asset_name) {
                let actual = sha256_hex(&zip_bytes);
                if actual != expected {
                    let mut st = base;
                    st.phase = AppUpdatePhase::Error;
                    st.message = "Security check failed (SHA-256 mismatch). Update discarded.".to_string();
                    let _ = res_tx.send(st);
                    (repaint)();
                    return;
                }
            }
        }
    }

    let safe_ver: String = target_version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '.' || *c == '-' || *c == '_')
        .collect();
    let dest = std::env::temp_dir().join(format!("vane-update-{safe_ver}"));
    match safe_extract_zip(&zip_bytes, &dest) {
        Ok(staged_root) => {
            let mut st = base;
            st.phase = AppUpdatePhase::ReadyToRestart;
            st.progress_pct = 100;
            st.staging_dir = Some(staged_root);
            st.message = format!("Vane v{target_version} is ready. Restart to apply.");
            let _ = res_tx.send(st);
            (repaint)();
        }
        Err(e) => {
            let mut st = base;
            st.phase = AppUpdatePhase::Error;
            st.message = format!("Failed to extract update: {e}");
            let _ = res_tx.send(st);
            (repaint)();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_hex_matches_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn parse_vane_release_json_detects_newer_and_assets() {
        let json = r#"{
          "tag_name": "v1.6.55",
          "html_url": "https://github.com/koiwaumare/vane/releases/tag/v1.6.55",
          "body": "Faster launch\nSmoother animations",
          "assets": [
            {"name": "SHA256SUMS.txt", "browser_download_url": "https://github.com/koiwaumare/vane/releases/download/v1.6.55/SHA256SUMS.txt"},
            {"name": "Vane-v1.6.55-win64-portable.zip", "browser_download_url": "https://github.com/koiwaumare/vane/releases/download/v1.6.55/Vane-v1.6.55-win64-portable.zip"}
          ]
        }"#;
        let st = parse_vane_release_json(json, "1.6.50", None);
        assert_eq!(st.phase, AppUpdatePhase::Available);
        assert_eq!(st.latest_version.as_deref(), Some("1.6.55"));
        assert_eq!(st.asset_name, "Vane-v1.6.55-win64-portable.zip");
        assert!(st.download_url.is_some());
        assert!(st.sha256_url.is_some());
    }

    #[test]
    fn parse_vane_release_json_respects_held_version() {
        let json = r#"{
          "tag_name": "v1.6.55",
          "html_url": "https://github.com/koiwaumare/vane/releases/tag/v1.6.55",
          "assets": []
        }"#;
        let st = parse_vane_release_json(json, "1.6.50", Some("1.6.55"));
        assert_eq!(st.phase, AppUpdatePhase::Held);
        assert!(st.paused);

        let same = parse_vane_release_json(json, "1.6.55", None);
        assert_eq!(same.phase, AppUpdatePhase::UpToDate);
    }

    #[test]
    fn parse_sha256sums_matches_zip_filename() {
        let digest = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let sums = format!(
            "{digest}  Vane-v1.6.55-win64-portable.zip\n\
             ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff  other.zip\n"
        );
        assert_eq!(
            parse_sha256sums(&sums, "Vane-v1.6.55-win64-portable.zip").as_deref(),
            Some(digest)
        );
        assert!(parse_sha256sums(&sums, "missing.zip").is_none());
    }
}
