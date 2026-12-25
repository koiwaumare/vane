//! Native PDF Studio file I/O (Open/Save dialogs + pure-Rust base64 codec).

use std::fs;
use std::path::{Path, PathBuf};

#[cfg(windows)]
pub fn prompt_open_pdf_dialog() -> Option<PathBuf> {
    use core::mem::zeroed;
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_NOCHANGEDIR, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };

    let mut file_buf = vec![0u16; 1024];
    let title_w: Vec<u16> = "Open PDF in Vane PDF Studio\0".encode_utf16().collect();
    let filter_w: Vec<u16> = "PDF Documents (*.pdf)\0*.pdf\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();

    unsafe {
        let mut ofn: OPENFILENAMEW = zeroed();
        ofn.lStructSize = core::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.lpstrFilter = filter_w.as_ptr();
        ofn.lpstrFile = file_buf.as_mut_ptr();
        ofn.nMaxFile = file_buf.len() as u32;
        ofn.lpstrTitle = title_w.as_ptr();
        ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if GetOpenFileNameW(&mut ofn) != 0 {
            let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            let sel = String::from_utf16_lossy(&file_buf[..end]);
            if !sel.trim().is_empty() {
                return Some(PathBuf::from(sel));
            }
        }
    }
    None
}

#[cfg(not(windows))]
pub fn prompt_open_pdf_dialog() -> Option<PathBuf> {
    None
}

#[cfg(windows)]
pub fn prompt_save_pdf_dialog(suggested: &str) -> Option<PathBuf> {
    use core::mem::zeroed;
    use windows_sys::Win32::UI::Controls::Dialogs::{
        GetSaveFileNameW, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
    };

    let mut file_buf = vec![0u16; 1024];
    let sw: Vec<u16> = suggested.encode_utf16().collect();
    let len = sw.len().min(file_buf.len() - 1);
    file_buf[..len].copy_from_slice(&sw[..len]);

    let title_w: Vec<u16> = "Save PDF Document\0".encode_utf16().collect();
    let filter_w: Vec<u16> = "PDF Documents (*.pdf)\0*.pdf\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let def_ext: Vec<u16> = "pdf\0".encode_utf16().collect();

    unsafe {
        let mut ofn: OPENFILENAMEW = zeroed();
        ofn.lStructSize = core::mem::size_of::<OPENFILENAMEW>() as u32;
        ofn.lpstrFilter = filter_w.as_ptr();
        ofn.lpstrFile = file_buf.as_mut_ptr();
        ofn.nMaxFile = file_buf.len() as u32;
        ofn.lpstrTitle = title_w.as_ptr();
        ofn.lpstrDefExt = def_ext.as_ptr();
        ofn.Flags = OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        if GetSaveFileNameW(&mut ofn) != 0 {
            let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
            let sel = String::from_utf16_lossy(&file_buf[..end]);
            if !sel.trim().is_empty() {
                return Some(PathBuf::from(sel));
            }
        }
    }
    None
}

#[cfg(not(windows))]
pub fn prompt_save_pdf_dialog(_suggested: &str) -> Option<PathBuf> {
    None
}

pub fn read_pdf_base64(path: &Path) -> Result<(String, String), String> {
    const MAX_PDF_BYTES: u64 = 32 * 1024 * 1024;
    let meta = fs::metadata(path).map_err(|e| format!("Cannot read PDF: {e}"))?;
    if meta.len() > MAX_PDF_BYTES {
        return Err("PDF exceeds 32 MB inline editor limit.".to_string());
    }
    let bytes = fs::read(path).map_err(|e| format!("Read failed: {e}"))?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("document.pdf")
        .to_string();
    Ok((name, crate::capture::encode_base64(&bytes)))
}

pub fn save_pdf_from_base64(path: &Path, b64: &str) -> Result<usize, String> {
    let clean = b64
        .trim()
        .strip_prefix("data:application/pdf;base64,")
        .unwrap_or(b64.trim());
    let bytes = decode_base64(clean).ok_or_else(|| "Invalid base64 PDF payload.".to_string())?;
    fs::write(path, &bytes).map_err(|e| format!("Save PDF failed: {e}"))?;
    Ok(bytes.len())
}

/// Registers "Open with Vane PDF Studio" in Windows Explorer's `.pdf` context menu
/// and "Open with" list under `HKCU\Software\Classes` (no admin rights required).
#[cfg(windows)]
pub fn register_windows_pdf_context_menu(exe_path: &Path) -> Result<(), String> {
    use core::ptr;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_WRITE,
        REG_OPTION_NON_VOLATILE, REG_SZ,
    };
    use windows_sys::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(core::iter::once(0)).collect()
    }
    fn set_sz(subkey: &str, name: Option<&str>, value: &str) -> Result<(), String> {
        let sk_w = to_wide(subkey);
        let mut hkey: HKEY = ptr::null_mut();
        let rc = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                sk_w.as_ptr(),
                0,
                ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                ptr::null(),
                &mut hkey,
                ptr::null_mut(),
            )
        };
        if rc != 0 {
            return Err(format!("RegCreateKeyExW failed ({rc}) for {subkey}"));
        }
        let val_w = to_wide(value);
        let name_w = name.map(to_wide);
        let name_ptr = name_w.as_ref().map_or(ptr::null(), |w| w.as_ptr());
        let rc2 = unsafe {
            RegSetValueExW(
                hkey,
                name_ptr,
                0,
                REG_SZ,
                val_w.as_ptr() as *const u8,
                (val_w.len() * 2) as u32,
            )
        };
        unsafe {
            RegCloseKey(hkey);
        }
        if rc2 != 0 {
            return Err(format!("RegSetValueExW failed ({rc2}) for {subkey}"));
        }
        Ok(())
    }

    let exe_str = exe_path.to_string_lossy();
    let cmd = format!("\"{exe_str}\" \"%1\"");
    let icon = format!("{exe_str},0");

    set_sz(r"Software\Classes\Applications\Vane.exe", Some("FriendlyAppName"), "Vane Browser")?;
    set_sz(r"Software\Classes\Applications\Vane.exe\SupportedTypes", Some(".pdf"), "")?;
    set_sz(r"Software\Classes\Applications\Vane.exe\shell\open\command", None, &cmd)?;

    set_sz(
        r"Software\Classes\SystemFileAssociations\.pdf\shell\OpenWithVane",
        Some("MUIVerb"),
        "Open with Vane PDF Studio",
    )?;
    set_sz(
        r"Software\Classes\SystemFileAssociations\.pdf\shell\OpenWithVane",
        Some("Icon"),
        &icon,
    )?;
    set_sz(
        r"Software\Classes\SystemFileAssociations\.pdf\shell\OpenWithVane\command",
        None,
        &cmd,
    )?;

    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, ptr::null(), ptr::null());
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn register_windows_pdf_context_menu(_exe_path: &Path) -> Result<(), String> {
    Ok(())
}

pub fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let mut vals = Vec::with_capacity(input.len());
    for b in input.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => 64,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return None,
        };
        vals.push(v);
    }
    if vals.len() % 4 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(vals.len() * 3 / 4);
    for chunk in vals.chunks_exact(4) {
        if chunk[0] == 64 || chunk[1] == 64 {
            return None;
        }
        let n = ((chunk[0] as u32) << 18)
            | ((chunk[1] as u32) << 12)
            | ((if chunk[2] == 64 { 0 } else { chunk[2] } as u32) << 6)
            | (if chunk[3] == 64 { 0 } else { chunk[3] } as u32);
        out.push(((n >> 16) & 0xFF) as u8);
        if chunk[2] != 64 {
            out.push(((n >> 8) & 0xFF) as u8);
        }
        if chunk[3] != 64 {
            out.push((n & 0xFF) as u8);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trips_binary_pdf_header() {
        let sample = b"%PDF-1.4\n%Vane\x00\xFF\x80\x12";
        let enc = crate::capture::encode_base64(sample);
        let dec = decode_base64(&enc).unwrap();
        assert_eq!(dec, sample);
    }
}
