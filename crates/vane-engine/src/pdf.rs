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
