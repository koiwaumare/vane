//! `vEngineWorker` — Dedicated branded subprocess host for `VaneOS` -> `vEngine` (CEF 158).
//!
//! Runs Chromium renderer, GPU, utility, and network child processes under Vane's own
//! executable name and Concept B — Compass Cut icon (zero `msedgewebview2.exe`).

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use std::path::PathBuf;

#[cfg(target_os = "windows")]
fn find_cef_runtime_dir() -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("runtime").join("cef"));
            candidates.push(dir.to_path_buf());
        }
    }
    for var in ["VANE_CEF_DIR", "CEF_PATH"] {
        if let Ok(val) = std::env::var(var) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                candidates.push(PathBuf::from(trimmed));
            }
        }
    }
    if let Ok(profile) = std::env::var("USERPROFILE") {
        candidates.push(PathBuf::from(profile).join(".local").join("share").join("cef"));
    }
    candidates.into_iter().find(|p| p.join("libcef.dll").is_file())
}

#[cfg(target_os = "windows")]
fn prepare_dll_dir() {
    use std::os::windows::ffi::OsStrExt;
    if let Some(dir) = find_cef_runtime_dir() {
        let wide: Vec<u16> = dir
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        unsafe {
            windows_sys::Win32::System::LibraryLoader::SetDllDirectoryW(wide.as_ptr());
        }
    }
}

fn main() {
    #[cfg(target_os = "windows")]
    prepare_dll_dir();

    // Ensure CEF API hash matches the compiled wrapper before invoking execute_process.
    let _ = cef::api_hash(cef::sys::CEF_API_VERSION_LAST, 0);

    let args = cef::args::Args::new();
    let exit_code = cef::execute_process(Some(args.as_main_args()), None, std::ptr::null_mut());
    if exit_code >= 0 {
        std::process::exit(exit_code);
    }
}
