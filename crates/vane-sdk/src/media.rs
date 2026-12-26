//! Pure-Rust image decoder (`PNG` via `image` + `JPEG` via `zune-jpeg`).

use std::io::Cursor;

use image::{imageops::FilterType, RgbaImage};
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
}
