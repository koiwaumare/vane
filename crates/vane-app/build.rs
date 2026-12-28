use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../Cargo.toml");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR missing"));
    let ico_path = out_dir.join("vane.ico");
    let manifest_path = out_dir.join("vane.manifest");
    let rc_path = out_dir.join("vane.rc");
    let res_path = out_dir.join("vane.res");

    let sizes: &[u32] = &[16, 24, 32, 48, 64, 256];
    let ico_bytes = build_ico_bytes(sizes);
    fs::write(&ico_path, ico_bytes).expect("failed to write vane.ico");

    let manifest_xml = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0" xmlns:asmv3="urn:schemas-microsoft-com:asm.v3">
  <asmv3:application>
    <asmv3:windowsSettings>
      <dpiAware xmlns="http://schemas.microsoft.com/SMI/2005/WindowsSettings">true/pm</dpiAware>
      <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
    </asmv3:windowsSettings>
  </asmv3:application>
</assembly>
"#;
    fs::write(&manifest_path, manifest_xml).expect("failed to write vane.manifest");

    let ico_rc_escaped = ico_path.to_string_lossy().replace('\\', "\\\\");
    let manifest_rc_escaped = manifest_path.to_string_lossy().replace('\\', "\\\\");
    let pkg_ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "0.0.0".to_string());
    let mut ver_parts = pkg_ver.split('.').map(|s| s.parse::<u32>().unwrap_or(0));
    let (v_maj, v_min, v_pat) = (
        ver_parts.next().unwrap_or(0),
        ver_parts.next().unwrap_or(0),
        ver_parts.next().unwrap_or(0),
    );
    let rc_content = format!(
        r#"1 ICON "{ico_rc_escaped}"
1 24 "{manifest_rc_escaped}"

1 VERSIONINFO
FILEVERSION {v_maj},{v_min},{v_pat},0
PRODUCTVERSION {v_maj},{v_min},{v_pat},0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "CompanyName", "Vane\0"
            VALUE "FileDescription", "Vane Browser\0"
            VALUE "FileVersion", "{v_maj}.{v_min}.{v_pat}.0\0"
            VALUE "InternalName", "Vane\0"
            VALUE "LegalCopyright", "Copyright (c) 2026 Vane\0"
            VALUE "OriginalFilename", "Vane.exe\0"
            VALUE "ProductName", "Vane\0"
            VALUE "ProductVersion", "{v_maj}.{v_min}.{v_pat}\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 0x04B0
    END
END
"#
    );
    fs::write(&rc_path, rc_content).expect("failed to write vane.rc");

    let rc_exe = find_rc_exe().expect("Windows rc.exe not found");
    let status = Command::new(rc_exe)
        .arg("/nologo")
        .arg("/fo")
        .arg(&res_path)
        .arg(&rc_path)
        .status()
        .expect("failed to run rc.exe");
    assert!(status.success(), "rc.exe failed with status {status}");

    println!("cargo:rustc-link-arg-bins={}", res_path.display());
    println!("cargo:rustc-link-arg-bins=/DELAYLOAD:libcef.dll");
    println!("cargo:rustc-link-lib=delayimp");
}

fn find_rc_exe() -> Option<PathBuf> {
    if let Ok(st) = Command::new("rc.exe").arg("/?").output() {
        if st.status.success() || !st.stdout.is_empty() || !st.stderr.is_empty() {
            return Some(PathBuf::from("rc.exe"));
        }
    }
    let kits_bin = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(kits_bin) {
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.join("x64").join("rc.exe").exists())
            .collect();
        versions.sort();
        if let Some(latest) = versions.pop() {
            return Some(latest.join("x64").join("rc.exe"));
        }
    }
    None
}

fn cross(ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    ax * by - ay * bx
}

fn point_in_quad(px: f32, py: f32, q: [(f32, f32); 4]) -> bool {
    let mut pos = false;
    let mut neg = false;
    for i in 0..4 {
        let (x1, y1) = q[i];
        let (x2, y2) = q[(i + 1) % 4];
        let c = cross(x2 - x1, y2 - y1, px - x1, py - y1);
        if c > 0.0 {
            pos = true;
        } else if c < 0.0 {
            neg = true;
        }
    }
    !(pos && neg)
}

fn blend(dst: &mut [f32; 4], rgb: [f32; 3], a: f32) {
    let alpha = a.clamp(0.0, 1.0);
    if alpha <= 0.0 {
        return;
    }
    let out_a = alpha + dst[3] * (1.0 - alpha);
    if out_a <= 0.0001 {
        return;
    }
    for c in 0..3 {
        dst[c] = (rgb[c] * alpha + dst[c] * dst[3] * (1.0 - alpha)) / out_a;
    }
    dst[3] = out_a;
}

/// Renders the approved Concept B — Compass Cut inside a crisp Pure Porcelain squircle
/// so Task Manager (light) and Taskbar/Volume Mixer (dark) both show a razor-sharp mark.
fn render_icon_rgba(size: u32) -> Vec<u8> {
    let s = size as usize;
    let mut rgba = vec![0u8; s * s * 4];

    let bg_white = [1.0_f32, 1.0, 1.0];
    let rim_col = [0xCB as f32 / 255.0, 0xD5 as f32 / 255.0, 0xE1 as f32 / 255.0];
    let slate = [0x15 as f32 / 255.0, 0x1D as f32 / 255.0, 0x33 as f32 / 255.0];
    let cobalt = [0x25 as f32 / 255.0, 0x63 as f32 / 255.0, 0xEB as f32 / 255.0];

    // Exact convex decomposition of Concept B — Compass Cut mapped to [0, 1] inside the squircle
    let quad_left = [
        (52.00 / 256.0, 62.00 / 256.0),
        (91.65 / 256.0, 62.00 / 256.0),
        (147.83 / 256.0, 159.29 / 256.0),
        (128.00 / 256.0, 193.64 / 256.0),
    ];
    let quad_stub = [
        (128.00 / 256.0, 124.96 / 256.0),
        (137.91 / 256.0, 107.79 / 256.0),
        (167.65 / 256.0, 124.96 / 256.0),
        (147.83 / 256.0, 159.29 / 256.0),
    ];
    let quad_fin = [
        (164.35 / 256.0, 62.00 / 256.0),
        (204.00 / 256.0, 62.00 / 256.0),
        (175.91 / 256.0, 110.65 / 256.0),
        (146.17 / 256.0, 93.48 / 256.0),
    ];

    let samples: &[f32] = if size >= 128 {
        &[0.25, 0.75]
    } else {
        &[0.125, 0.375, 0.625, 0.875]
    };
    let sample_count = (samples.len() * samples.len()) as f32;
    let margin = if size <= 24 { 0.02_f32 } else { 0.039_f32 };
    let corner = 0.215_f32;
    let rim_w = (1.6 / size as f32).max(0.018);

    for y in 0..s {
        for x in 0..s {
            let mut acc = [0.0_f32; 4];
            for &sy in samples {
                for &sx in samples {
                    let nx = (x as f32 + sx) / size as f32;
                    let ny = (y as f32 + sy) / size as f32;
                    let fx = (nx - 0.5).abs() - (0.5 - margin - corner);
                    let fy = (ny - 0.5).abs() - (0.5 - margin - corner);
                    let sq = fx.max(0.0).hypot(fy.max(0.0)) + fx.max(fy).min(0.0) - corner;

                    let mut col = [0.0_f32; 4];
                    if sq <= 0.0 {
                        blend(&mut col, bg_white, 1.0);
                        if sq > -rim_w {
                            blend(&mut col, rim_col, 0.92);
                        }
                        if point_in_quad(nx, ny, quad_left) || point_in_quad(nx, ny, quad_stub) {
                            blend(&mut col, slate, 1.0);
                        }
                        if point_in_quad(nx, ny, quad_fin) {
                            blend(&mut col, cobalt, 1.0);
                        }
                    }
                    for c in 0..4 {
                        acc[c] += col[c];
                    }
                }
            }
            let idx = (y * s + x) * 4;
            for c in 0..4 {
                rgba[idx + c] = ((acc[c] / sample_count).clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }
    rgba
}

/// Encodes an uncompressed 32-bit BGRA DIB BMP + 1-bpp AND mask frame required by
/// Windows Task Manager, Explorer, and Volume Mixer small-icon extractors.
fn encode_dib_frame(rgba: &[u8], sz: u32) -> Vec<u8> {
    let s = sz as usize;
    let xor_bytes = s * s * 4;
    let and_stride = ((s + 31) / 32) * 4;
    let and_bytes = and_stride * s;

    let mut out = Vec::with_capacity(40 + xor_bytes + and_bytes);
    // BITMAPINFOHEADER (40 bytes)
    out.extend_from_slice(&40u32.to_le_bytes()); // biSize
    out.extend_from_slice(&(sz as i32).to_le_bytes()); // biWidth
    out.extend_from_slice(&((sz * 2) as i32).to_le_bytes()); // biHeight (XOR + AND)
    out.extend_from_slice(&1u16.to_le_bytes()); // biPlanes
    out.extend_from_slice(&32u16.to_le_bytes()); // biBitCount
    out.extend_from_slice(&0u32.to_le_bytes()); // biCompression (BI_RGB)
    out.extend_from_slice(&((xor_bytes + and_bytes) as u32).to_le_bytes()); // biSizeImage
    out.extend_from_slice(&0i32.to_le_bytes()); // biXPelsPerMeter
    out.extend_from_slice(&0i32.to_le_bytes()); // biYPelsPerMeter
    out.extend_from_slice(&0u32.to_le_bytes()); // biClrUsed
    out.extend_from_slice(&0u32.to_le_bytes()); // biClrImportant

    // Bottom-up BGRA XOR bitmap
    for y in (0..s).rev() {
        for x in 0..s {
            let idx = (y * s + x) * 4;
            out.push(rgba[idx + 2]); // B
            out.push(rgba[idx + 1]); // G
            out.push(rgba[idx]); // R
            out.push(rgba[idx + 3]); // A
        }
    }

    // Bottom-up 1-bpp AND mask (1 = transparent, 0 = opaque)
    for y in (0..s).rev() {
        let row_start = out.len();
        out.resize(row_start + and_stride, 0u8);
        for x in 0..s {
            let alpha = rgba[(y * s + x) * 4 + 3];
            if alpha < 16 {
                out[row_start + (x / 8)] |= 1 << (7 - (x % 8));
            }
        }
    }

    out
}

fn build_ico_bytes(sizes: &[u32]) -> Vec<u8> {
    let mut frames: Vec<(u32, Vec<u8>)> = Vec::with_capacity(sizes.len());
    for &sz in sizes {
        let rgba = render_icon_rgba(sz);
        let data = if sz >= 256 {
            let mut buf = Vec::new();
            use image::ImageEncoder;
            let encoder = image::codecs::png::PngEncoder::new(&mut buf);
            encoder
                .write_image(&rgba, sz, sz, image::ExtendedColorType::Rgba8)
                .expect("PNG encode failed");
            buf
        } else {
            encode_dib_frame(&rgba, sz)
        };
        frames.push((sz, data));
    }

    let count = frames.len() as u16;
    let mut out = Vec::new();
    // ICONDIR header
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type = icon
    out.extend_from_slice(&count.to_le_bytes());

    let mut offset = 6u32 + (frames.len() as u32) * 16;
    for (sz, data) in &frames {
        let dim = if *sz >= 256 { 0u8 } else { *sz as u8 };
        out.push(dim); // width
        out.push(dim); // height
        out.push(0); // color count
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bpp
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += data.len() as u32;
    }
    for (_, data) in &frames {
        out.extend_from_slice(data);
    }
    out
}
