//! Pure-Rust image & vector stack: `PNG`, `WebP`, `GIF` (`image`), `JPEG` (`zune-jpeg`),
//! and `SVG` rasterization (`resvg` + `tiny-skia`).

use std::io::Cursor;

use image::{imageops::FilterType, RgbaImage};
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Tree};
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::JpegDecoder;

const MAX_IMAGE_BYTES: usize = 4 * 1024 * 1024;

#[derive(Debug, Clone)]
pub struct VDecodedImage {
    pub url: String,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn downscale_rgba(img: RgbaImage, max_dim: u32) -> RgbaImage {
    let (w, h) = img.dimensions();
    if w <= max_dim && h <= max_dim {
        return img;
    }
    let scale = (max_dim as f32 / w.max(h) as f32).min(1.0);
    let nw = ((w as f32 * scale).round() as u32).max(1);
    let nh = ((h as f32 * scale).round() as u32).max(1);
    image::imageops::resize(&img, nw, nh, FilterType::Triangle)
}

fn is_svg_payload(url: &str, bytes: &[u8]) -> bool {
    let lower_u = url.to_ascii_lowercase();
    if lower_u.contains(".svg") {
        return true;
    }
    let head = &bytes[..bytes.len().min(256)];
    let txt = String::from_utf8_lossy(head).to_ascii_lowercase();
    let trimmed = txt.trim_start();
    trimmed.starts_with("<svg") || (trimmed.starts_with("<?xml") && trimmed.contains("<svg"))
}

fn rasterize_svg(bytes: &[u8], max_dim: u32) -> Option<(u32, u32, Vec<u8>)> {
    let opts = Options::default();
    let tree = Tree::from_data(bytes, &opts).ok()?;
    let sz = tree.size();
    let src_w = sz.width().max(1.0);
    let src_h = sz.height().max(1.0);
    let cap = max_dim.max(24) as f32;
    let scale = if src_w.max(src_h) > cap {
        cap / src_w.max(src_h)
    } else if src_w.max(src_h) < 24.0 {
        24.0 / src_w.max(src_h)
    } else {
        1.0
    };
    let w = (src_w * scale).round().clamp(1.0, cap) as u32;
    let h = (src_h * scale).round().clamp(1.0, cap) as u32;
    let mut pixmap = Pixmap::new(w, h)?;
    let tf = Transform::from_scale(w as f32 / src_w, h as f32 / src_h);
    resvg::render(&tree, tf, &mut pixmap.as_mut());
    // Convert premultiplied RGBA from tiny-skia into unpremultiplied RGBA8 for egui
    let mut rgba = Vec::with_capacity((w as usize) * (h as usize) * 4);
    for px in pixmap.pixels() {
        let c = px.demultiply();
        rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    Some((w, h, rgba))
}

fn decode_jpeg_bytes(bytes: &[u8]) -> Option<RgbaImage> {
    let mut decoder = JpegDecoder::new(Cursor::new(bytes));
    let pixels = decoder.decode().ok()?;
    let info = decoder.info()?;
    let w = info.width as u32;
    let h = info.height as u32;
    if w == 0 || h == 0 || w > 8192 || h > 8192 {
        return None;
    }
    let cs = decoder.output_colorspace().unwrap_or(ColorSpace::RGB);
    let expected = (w as usize) * (h as usize);
    let mut rgba = Vec::with_capacity(expected * 4);
    match cs {
        ColorSpace::RGBA => {
            if pixels.len() < expected * 4 {
                return None;
            }
            rgba.extend_from_slice(&pixels[..expected * 4]);
        }
        ColorSpace::RGB => {
            if pixels.len() < expected * 3 {
                return None;
            }
            for chunk in pixels[..expected * 3].chunks_exact(3) {
                rgba.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
        }
        ColorSpace::Luma => {
            if pixels.len() < expected {
                return None;
            }
            for &g in &pixels[..expected] {
                rgba.extend_from_slice(&[g, g, g, 255]);
            }
        }
        ColorSpace::LumaA => {
            if pixels.len() < expected * 2 {
                return None;
            }
            for chunk in pixels[..expected * 2].chunks_exact(2) {
                rgba.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
        }
        _ => return None,
    }
    RgbaImage::from_raw(w, h, rgba)
}

pub fn decode_image_rgba(url: &str, bytes: &[u8], max_dim: u32) -> Option<VDecodedImage> {
    if bytes.is_empty() || bytes.len() > MAX_IMAGE_BYTES {
        return None;
    }
    if is_svg_payload(url, bytes) {
        let (width, height, rgba) = rasterize_svg(bytes, max_dim)?;
        return Some(VDecodedImage {
            url: url.to_string(),
            width,
            height,
            rgba,
        });
    }
    let is_jpeg = bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xD8;
    let img = if is_jpeg {
        decode_jpeg_bytes(bytes)?
    } else {
        image::load_from_memory(bytes).ok()?.into_rgba8()
    };
    let fitted = downscale_rgba(img, max_dim.max(16));
    let (width, height) = fitted.dimensions();
    Some(VDecodedImage {
        url: url.to_string(),
        width,
        height,
        rgba: fitted.into_raw(),
    })
}

/// Decodes a local OS desktop wallpaper (PNG, JPEG, BMP, WebP, GIF up to 32 MB) for external-layer Liquid Glass.
pub fn decode_desktop_wallpaper_rgba(bytes: &[u8], max_dim: u32) -> Option<VDecodedImage> {
    const MAX_WALLPAPER_BYTES: usize = 32 * 1024 * 1024;
    if bytes.is_empty() || bytes.len() > MAX_WALLPAPER_BYTES {
        return None;
    }
    let is_jpeg = bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xD8;
    let img = if is_jpeg {
        decode_jpeg_bytes(bytes)?
    } else {
        image::load_from_memory(bytes).ok()?.into_rgba8()
    };
    let fitted = downscale_rgba(img, max_dim.max(64));
    let (width, height) = fitted.dimensions();
    Some(VDecodedImage {
        url: "desktop://wallpaper".to_string(),
        width,
        height,
        rgba: fitted.into_raw(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_generated_png_into_rgba() {
        let mut src = RgbaImage::new(4, 4);
        for px in src.pixels_mut() {
            *px = image::Rgba([37, 99, 235, 255]);
        }
        let mut buf = Vec::new();
        src.write_to(&mut Cursor::new(&mut buf), image::ImageFormat::Png)
            .unwrap();
        let decoded = decode_image_rgba("https://example.com/dot.png", &buf, 512).unwrap();
        assert_eq!(decoded.width, 4);
        assert_eq!(decoded.height, 4);
        assert_eq!(&decoded.rgba[..4], &[37, 99, 235, 255]);
    }

    #[test]
    fn rasterizes_svg_into_unpremultiplied_rgba() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="32" viewBox="0 0 64 32">
            <rect width="64" height="32" fill="#2563eb"/>
        </svg>"##;
        let decoded = decode_image_rgba("https://example.com/brand.svg", svg, 512).unwrap();
        assert_eq!(decoded.width, 64);
        assert_eq!(decoded.height, 32);
        assert_eq!(&decoded.rgba[..4], &[0x25, 0x63, 0xEB, 255]);
    }
}
