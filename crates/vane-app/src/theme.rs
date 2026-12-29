use eframe::egui::{self, Color32, CornerRadius, Rect, Stroke, Visuals};
use material_colors::color::Argb;
use material_colors::theme::ThemeBuilder;
use vane_core::{AccentTheme, ButtonMaterialStyle, TabGroupColor, ThemeMode, WindowSurfaceStyle};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub frame_bg: Color32,
    pub canvas: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub surface_elevated: Color32,
    pub border: Color32,
    pub hairline: Color32,
    pub ink: Color32,
    pub ink_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_on: Color32,
    pub tab_active_bg: Color32,
    pub handle_col: Color32,
    pub shield_green: Color32,
    pub warning: Color32,
    pub error: Color32,
    pub close_hover: Color32,
    pub button_material: ButtonMaterialStyle,
    pub clear_lens: bool,
}

impl Palette {
    pub fn with_button_material(mut self, m: ButtonMaterialStyle) -> Self {
        self.button_material = m;
        self
    }

    pub fn with_clear_lens(mut self, enabled: bool) -> Self {
        self.clear_lens = enabled;
        self
    }

    pub fn is_dark(self) -> bool {
        self.canvas.r() < 40 && self.canvas.g() < 40
    }
}

pub fn css_hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

pub fn swatch_color(accent: AccentTheme, dark: bool) -> Color32 {
    match (accent, dark) {
        (AccentTheme::Cloud, false) => Color32::from_rgb(0x3B, 0x6C, 0xF5),
        (AccentTheme::Cloud, true) => Color32::from_rgb(0x66, 0x99, 0xFF),
        (AccentTheme::Blossom, false) => Color32::from_rgb(0xD9, 0x4E, 0x7A),
        (AccentTheme::Blossom, true) => Color32::from_rgb(0xF2, 0x79, 0x9F),
        (AccentTheme::Sage, false) => Color32::from_rgb(0x22, 0x8B, 0x65),
        (AccentTheme::Sage, true) => Color32::from_rgb(0x47, 0xC4, 0x96),
        (AccentTheme::Lavender, false) => Color32::from_rgb(0x6D, 0x56, 0xD6),
        (AccentTheme::Lavender, true) => Color32::from_rgb(0x9A, 0x86, 0xF2),
        (AccentTheme::Paper, false) => Color32::from_rgb(0x2E, 0x35, 0x44),
        (AccentTheme::Paper, true) => Color32::from_rgb(0xD5, 0xDB, 0xE6),
    }
}

pub fn tab_group_color(color: TabGroupColor, dark: bool) -> Color32 {
    match (color, dark) {
        (TabGroupColor::Blue, false) => Color32::from_rgb(0x3B, 0x6C, 0xF5),
        (TabGroupColor::Blue, true) => Color32::from_rgb(0x66, 0x99, 0xFF),
        (TabGroupColor::Rose, false) => Color32::from_rgb(0xD9, 0x4E, 0x7A),
        (TabGroupColor::Rose, true) => Color32::from_rgb(0xF2, 0x79, 0x9F),
        (TabGroupColor::Emerald, false) => Color32::from_rgb(0x1D, 0x8A, 0x62),
        (TabGroupColor::Emerald, true) => Color32::from_rgb(0x47, 0xC4, 0x96),
        (TabGroupColor::Violet, false) => Color32::from_rgb(0x6D, 0x56, 0xD6),
        (TabGroupColor::Violet, true) => Color32::from_rgb(0x9A, 0x86, 0xF2),
        (TabGroupColor::Amber, false) => Color32::from_rgb(0xC2, 0x75, 0x0A),
        (TabGroupColor::Amber, true) => Color32::from_rgb(0xF5, 0xB3, 0x42),
        (TabGroupColor::Slate, false) => Color32::from_rgb(0x52, 0x60, 0x75),
        (TabGroupColor::Slate, true) => Color32::from_rgb(0x98, 0xA6, 0xBD),
    }
}

pub fn palette(mode: ThemeMode, accent: AccentTheme) -> Palette {
    let bm = ButtonMaterialStyle::LiquidGlass;
    match (mode, accent) {
        // Light mode tinted frames with hue-tinted ink_muted (>= 4.5:1 contrast)
        (ThemeMode::Paper, AccentTheme::Cloud) => Palette {
            frame_bg: Color32::from_rgb(0xE6, 0xEE, 0xFA),
            canvas: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface: Color32::from_rgb(0xDB, 0xE6, 0xF7),
            surface_hover: Color32::from_rgb(0xCF, 0xDD, 0xF2),
            surface_active: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_elevated: Color32::from_rgb(0xFA, 0xFC, 0xFF),
            border: Color32::from_rgb(0xC2, 0xD1, 0xE8),
            hairline: Color32::from_rgb(0xCE, 0xDB, 0xEE),
            ink: Color32::from_rgb(0x14, 0x20, 0x36),
            ink_muted: Color32::from_rgb(0x42, 0x55, 0x73),
            accent: Color32::from_rgb(0x3B, 0x6C, 0xF5),
            accent_soft: Color32::from_rgba_unmultiplied(0x3B, 0x6C, 0xF5, 36),
            accent_on: Color32::WHITE,
            tab_active_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            handle_col: Color32::from_rgb(0x42, 0x55, 0x73),
            shield_green: Color32::from_rgb(0x15, 0x80, 0x52),
            warning: Color32::from_rgb(0xB4, 0x69, 0x05),
            error: Color32::from_rgb(0xC8, 0x28, 0x36),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
            button_material: bm,
            clear_lens: false,
        },
        (ThemeMode::Paper, AccentTheme::Blossom) => Palette {
            frame_bg: Color32::from_rgb(0xFA, 0xE8, 0xEE),
            canvas: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface: Color32::from_rgb(0xF5, 0xDC, 0xE5),
            surface_hover: Color32::from_rgb(0xEF, 0xCF, 0xDA),
            surface_active: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_elevated: Color32::from_rgb(0xFF, 0xFA, 0xFC),
            border: Color32::from_rgb(0xE6, 0xC4, 0xD1),
            hairline: Color32::from_rgb(0xEC, 0xCF, 0xDA),
            ink: Color32::from_rgb(0x36, 0x15, 0x23),
            ink_muted: Color32::from_rgb(0x6E, 0x42, 0x54),
            accent: Color32::from_rgb(0xD9, 0x4E, 0x7A),
            accent_soft: Color32::from_rgba_unmultiplied(0xD9, 0x4E, 0x7A, 34),
            accent_on: Color32::WHITE,
            tab_active_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            handle_col: Color32::from_rgb(0x42, 0x55, 0x73),
            shield_green: Color32::from_rgb(0x15, 0x80, 0x52),
            warning: Color32::from_rgb(0xB4, 0x69, 0x05),
            error: Color32::from_rgb(0xC8, 0x28, 0x36),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
            button_material: bm,
            clear_lens: false,
        },
        (ThemeMode::Paper, AccentTheme::Sage) => Palette {
            frame_bg: Color32::from_rgb(0xE4, 0xF2, 0xEC),
            canvas: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface: Color32::from_rgb(0xD6, 0xEA, 0xE1),
            surface_hover: Color32::from_rgb(0xC8, 0xE2, 0xD6),
            surface_active: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_elevated: Color32::from_rgb(0xF9, 0xFD, 0xFB),
            border: Color32::from_rgb(0xB8, 0xD6, 0xC8),
            hairline: Color32::from_rgb(0xC6, 0xE0, 0xD4),
            ink: Color32::from_rgb(0x13, 0x2D, 0x23),
            ink_muted: Color32::from_rgb(0x3E, 0x61, 0x53),
            accent: Color32::from_rgb(0x22, 0x8B, 0x65),
            accent_soft: Color32::from_rgba_unmultiplied(0x22, 0x8B, 0x65, 34),
            accent_on: Color32::WHITE,
            tab_active_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            handle_col: Color32::from_rgb(0x42, 0x55, 0x73),
            shield_green: Color32::from_rgb(0x15, 0x80, 0x52),
            warning: Color32::from_rgb(0xB4, 0x69, 0x05),
            error: Color32::from_rgb(0xC8, 0x28, 0x36),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
            button_material: bm,
            clear_lens: false,
        },
        (ThemeMode::Paper, AccentTheme::Lavender) => Palette {
            frame_bg: Color32::from_rgb(0xEE, 0xEA, 0xFA),
            canvas: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface: Color32::from_rgb(0xE3, 0xDC, 0xF5),
            surface_hover: Color32::from_rgb(0xD8, 0xCF, 0xF0),
            surface_active: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_elevated: Color32::from_rgb(0xFB, 0xFA, 0xFF),
            border: Color32::from_rgb(0xCB, 0xC1, 0xE8),
            hairline: Color32::from_rgb(0xD6, 0xCE, 0xEE),
            ink: Color32::from_rgb(0x20, 0x19, 0x3A),
            ink_muted: Color32::from_rgb(0x52, 0x47, 0x73),
            accent: Color32::from_rgb(0x6D, 0x56, 0xD6),
            accent_soft: Color32::from_rgba_unmultiplied(0x6D, 0x56, 0xD6, 36),
            accent_on: Color32::WHITE,
            tab_active_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            handle_col: Color32::from_rgb(0x42, 0x55, 0x73),
            shield_green: Color32::from_rgb(0x15, 0x80, 0x52),
            warning: Color32::from_rgb(0xB4, 0x69, 0x05),
            error: Color32::from_rgb(0xC8, 0x28, 0x36),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
            button_material: bm,
            clear_lens: false,
        },
        (ThemeMode::Paper, AccentTheme::Paper) => Palette {
            frame_bg: Color32::from_rgb(0xF1, 0xF2, 0xF5),
            canvas: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface: Color32::from_rgb(0xE6, 0xE8, 0xEE),
            surface_hover: Color32::from_rgb(0xDC, 0xDF, 0xE7),
            surface_active: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            surface_elevated: Color32::from_rgb(0xFC, 0xFD, 0xFF),
            border: Color32::from_rgb(0xD2, 0xD6, 0xE0),
            hairline: Color32::from_rgb(0xDC, 0xE0, 0xE8),
            ink: Color32::from_rgb(0x18, 0x1C, 0x24),
            ink_muted: Color32::from_rgb(0x52, 0x59, 0x68),
            accent: Color32::from_rgb(0x2E, 0x35, 0x44),
            accent_soft: Color32::from_rgba_unmultiplied(0x2E, 0x35, 0x44, 28),
            accent_on: Color32::WHITE,
            tab_active_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
            handle_col: Color32::from_rgb(0x42, 0x55, 0x73),
            shield_green: Color32::from_rgb(0x15, 0x80, 0x52),
            warning: Color32::from_rgb(0xB4, 0x69, 0x05),
            error: Color32::from_rgb(0xC8, 0x28, 0x36),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
            button_material: bm,
            clear_lens: false,
        },
        // Dark mode: Obsidian-Graphite Hybrid (neutral matte, focused accents)
        (ThemeMode::Ink, AccentTheme::Cloud) => Palette {
            frame_bg: Color32::from_rgb(0x12, 0x14, 0x18),
            canvas: Color32::from_rgb(0x0E, 0x10, 0x13),
            surface: Color32::from_rgb(0x25, 0x29, 0x30),
            surface_hover: Color32::from_rgb(0x2E, 0x33, 0x3C),
            surface_active: Color32::from_rgb(0x2A, 0x2F, 0x38),
            surface_elevated: Color32::from_rgb(0x1C, 0x1F, 0x24),
            border: Color32::from_rgb(0x2F, 0x34, 0x3E),
            hairline: Color32::from_rgb(0x23, 0x27, 0x2F),
            ink: Color32::from_rgb(0xF4, 0xF6, 0xFA),
            ink_muted: Color32::from_rgb(0x97, 0xA0, 0xAE),
            accent: Color32::from_rgb(0x5E, 0x97, 0xFF),
            accent_soft: Color32::from_rgba_unmultiplied(0x5E, 0x97, 0xFF, 46),
            accent_on: Color32::from_rgb(0x0C, 0x15, 0x24),
            tab_active_bg: Color32::from_rgb(0x2A, 0x2F, 0x38),
            handle_col: Color32::from_rgb(0x97, 0xA0, 0xAE),
            shield_green: Color32::from_rgb(0x3D, 0xCF, 0x91),
            warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
            error: Color32::from_rgb(0xF4, 0x6A, 0x72),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
            button_material: bm,
            clear_lens: false,
        },
        (ThemeMode::Ink, AccentTheme::Blossom) => Palette {
            frame_bg: Color32::from_rgb(0x12, 0x14, 0x18),
            canvas: Color32::from_rgb(0x0E, 0x10, 0x13),
            surface: Color32::from_rgb(0x25, 0x29, 0x30),
            surface_hover: Color32::from_rgb(0x2E, 0x33, 0x3C),
            surface_active: Color32::from_rgb(0x2A, 0x2F, 0x38),
            surface_elevated: Color32::from_rgb(0x1C, 0x1F, 0x24),
            border: Color32::from_rgb(0x2F, 0x34, 0x3E),
            hairline: Color32::from_rgb(0x23, 0x27, 0x2F),
            ink: Color32::from_rgb(0xF4, 0xF6, 0xFA),
            ink_muted: Color32::from_rgb(0x97, 0xA0, 0xAE),
            accent: Color32::from_rgb(0xF2, 0x79, 0x9F),
            accent_soft: Color32::from_rgba_unmultiplied(0xF2, 0x79, 0x9F, 46),
            accent_on: Color32::from_rgb(0x21, 0x0E, 0x15),
            tab_active_bg: Color32::from_rgb(0x2A, 0x2F, 0x38),
            handle_col: Color32::from_rgb(0x97, 0xA0, 0xAE),
            shield_green: Color32::from_rgb(0x3D, 0xCF, 0x91),
            warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
            error: Color32::from_rgb(0xF4, 0x6A, 0x72),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
            button_material: bm,
            clear_lens: false,
        },
        (ThemeMode::Ink, AccentTheme::Sage) => Palette {
            frame_bg: Color32::from_rgb(0x12, 0x14, 0x18),
            canvas: Color32::from_rgb(0x0E, 0x10, 0x13),
            surface: Color32::from_rgb(0x25, 0x29, 0x30),
            surface_hover: Color32::from_rgb(0x2E, 0x33, 0x3C),
            surface_active: Color32::from_rgb(0x2A, 0x2F, 0x38),
            surface_elevated: Color32::from_rgb(0x1C, 0x1F, 0x24),
            border: Color32::from_rgb(0x2F, 0x34, 0x3E),
            hairline: Color32::from_rgb(0x23, 0x27, 0x2F),
            ink: Color32::from_rgb(0xF4, 0xF6, 0xFA),
            ink_muted: Color32::from_rgb(0x97, 0xA0, 0xAE),
            accent: Color32::from_rgb(0x47, 0xC4, 0x96),
            accent_soft: Color32::from_rgba_unmultiplied(0x47, 0xC4, 0x96, 46),
            accent_on: Color32::from_rgb(0x09, 0x1F, 0x16),
            tab_active_bg: Color32::from_rgb(0x2A, 0x2F, 0x38),
            handle_col: Color32::from_rgb(0x97, 0xA0, 0xAE),
            shield_green: Color32::from_rgb(0x47, 0xC4, 0x96),
            warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
            error: Color32::from_rgb(0xF4, 0x6A, 0x72),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
            button_material: bm,
            clear_lens: false,
        },
        (ThemeMode::Ink, AccentTheme::Lavender) => Palette {
            frame_bg: Color32::from_rgb(0x12, 0x14, 0x18),
            canvas: Color32::from_rgb(0x0E, 0x10, 0x13),
            surface: Color32::from_rgb(0x25, 0x29, 0x30),
            surface_hover: Color32::from_rgb(0x2E, 0x33, 0x3C),
            surface_active: Color32::from_rgb(0x2A, 0x2F, 0x38),
            surface_elevated: Color32::from_rgb(0x1C, 0x1F, 0x24),
            border: Color32::from_rgb(0x2F, 0x34, 0x3E),
            hairline: Color32::from_rgb(0x23, 0x27, 0x2F),
            ink: Color32::from_rgb(0xF4, 0xF6, 0xFA),
            ink_muted: Color32::from_rgb(0x97, 0xA0, 0xAE),
            accent: Color32::from_rgb(0x9A, 0x86, 0xF2),
            accent_soft: Color32::from_rgba_unmultiplied(0x9A, 0x86, 0xF2, 46),
            accent_on: Color32::from_rgb(0x14, 0x10, 0x29),
            tab_active_bg: Color32::from_rgb(0x2A, 0x2F, 0x38),
            handle_col: Color32::from_rgb(0x97, 0xA0, 0xAE),
            shield_green: Color32::from_rgb(0x3D, 0xCF, 0x91),
            warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
            error: Color32::from_rgb(0xF4, 0x6A, 0x72),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
            button_material: bm,
            clear_lens: false,
        },
        (ThemeMode::Ink, AccentTheme::Paper) => Palette {
            frame_bg: Color32::from_rgb(0x12, 0x14, 0x18),
            canvas: Color32::from_rgb(0x0E, 0x10, 0x13),
            surface: Color32::from_rgb(0x25, 0x29, 0x30),
            surface_hover: Color32::from_rgb(0x2E, 0x33, 0x3C),
            surface_active: Color32::from_rgb(0x2A, 0x2F, 0x38),
            surface_elevated: Color32::from_rgb(0x1C, 0x1F, 0x24),
            border: Color32::from_rgb(0x2F, 0x34, 0x3E),
            hairline: Color32::from_rgb(0x23, 0x27, 0x2F),
            ink: Color32::from_rgb(0xF4, 0xF6, 0xFA),
            ink_muted: Color32::from_rgb(0x97, 0xA0, 0xAE),
            accent: Color32::from_rgb(0xD5, 0xDB, 0xE6),
            accent_soft: Color32::from_rgba_unmultiplied(0xD5, 0xDB, 0xE6, 42),
            accent_on: Color32::from_rgb(0x12, 0x15, 0x1B),
            tab_active_bg: Color32::from_rgb(0x2A, 0x2F, 0x38),
            handle_col: Color32::from_rgb(0x97, 0xA0, 0xAE),
            shield_green: Color32::from_rgb(0x3D, 0xCF, 0x91),
            warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
            error: Color32::from_rgb(0xF4, 0x6A, 0x72),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
            button_material: bm,
            clear_lens: false,
        },
    }
}

pub fn parse_hex_rgb(raw: &str) -> Option<[u8; 3]> {
    let s = raw.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&s[0..2], 16).ok()?;
    let g = u8::from_str_radix(&s[2..4], 16).ok()?;
    let b = u8::from_str_radix(&s[4..6], 16).ok()?;
    Some([r, g, b])
}

fn relative_luminance(c: Color32) -> f32 {
    let lin = |v: u8| {
        let s = v as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
}

#[cfg(test)]
fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

fn rgb_to_hsl(c: Color32) -> (f32, f32, f32) {
    let r = c.r() as f32 / 255.0;
    let g = c.g() as f32 / 255.0;
    let b = c.b() as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;
    if (max - min).abs() < 1e-6 {
        return (0.0, 0.0, l);
    }
    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };
    let h = if (max - r).abs() < 1e-6 {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() < 1e-6 {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    } / 6.0;
    (h, s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> Color32 {
    if s <= 1e-6 {
        let v = (l.clamp(0.0, 1.0) * 255.0).round() as u8;
        return Color32::from_rgb(v, v, v);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue = |mut t: f32| -> f32 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    Color32::from_rgb(
        (hue(h + 1.0 / 3.0).clamp(0.0, 1.0) * 255.0).round() as u8,
        (hue(h).clamp(0.0, 1.0) * 255.0).round() as u8,
        (hue(h - 1.0 / 3.0).clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

/// Auto-adapts a light or saturated custom color into a crisp, readable dark surface
/// while keeping a subtle trace of its original hue.
pub fn adapt_color_for_dark_surface(c: Color32, target_l: f32) -> Color32 {
    let (h, s, l) = rgb_to_hsl(c);
    if l <= 0.22 {
        return hsl_to_rgb(h, s, l.clamp(0.05, 0.22));
    }
    let safe_s = s.min(0.16) * 0.72;
    hsl_to_rgb(h, safe_s, target_l.clamp(0.055, 0.20))
}

pub fn palette_with_custom(mode: ThemeMode, accent: AccentTheme, custom_hex: &str) -> Palette {
    let Some([r, g, b]) = parse_hex_rgb(custom_hex) else {
        return palette(mode, accent);
    };
    let custom = Color32::from_rgb(r, g, b);
    let lum = 0.2126 * (r as f32 / 255.0) + 0.7152 * (g as f32 / 255.0) + 0.0722 * (b as f32 / 255.0);
    let accent_on = if lum > 0.60 {
        Color32::from_rgb(0x14, 0x17, 0x1D)
    } else {
        Color32::WHITE
    };
    match mode {
        ThemeMode::Paper => {
            let accent_ui = if lum > 0.78 {
                lerp_color(custom, Color32::from_rgb(0x18, 0x20, 0x30), 0.35)
            } else {
                custom
            };
            Palette {
                frame_bg: lerp_color(Color32::from_rgb(0xF5, 0xF6, 0xF8), custom, 0.12),
                canvas: Color32::WHITE,
                surface: lerp_color(Color32::from_rgb(0xEE, 0xF0, 0xF4), custom, 0.17),
                surface_hover: lerp_color(Color32::from_rgb(0xE4, 0xE7, 0xED), custom, 0.22),
                surface_active: Color32::WHITE,
                surface_elevated: lerp_color(Color32::WHITE, custom, 0.04),
                border: lerp_color(Color32::from_rgb(0xD2, 0xD7, 0xE0), custom, 0.24),
                hairline: lerp_color(Color32::from_rgb(0xDC, 0xE1, 0xE9), custom, 0.18),
                ink: lerp_color(Color32::from_rgb(0x18, 0x1C, 0x24), custom, 0.14),
                ink_muted: lerp_color(Color32::from_rgb(0x4E, 0x56, 0x66), custom, 0.18),
                accent: accent_ui,
                accent_soft: Color32::from_rgba_unmultiplied(accent_ui.r(), accent_ui.g(), accent_ui.b(), 36),
                accent_on,
                tab_active_bg: Color32::WHITE,
                handle_col: lerp_color(Color32::from_rgb(0x4E, 0x56, 0x66), custom, 0.18),
                shield_green: Color32::from_rgb(0x15, 0x80, 0x52),
                warning: Color32::from_rgb(0xB4, 0x69, 0x05),
                error: Color32::from_rgb(0xC8, 0x28, 0x36),
                close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
                button_material: ButtonMaterialStyle::LiquidGlass,
                clear_lens: false,
            }
        }
        ThemeMode::Ink => {
            let accent_ui = if lum < 0.28 {
                lerp_color(custom, Color32::WHITE, 0.42)
            } else {
                custom
            };
            let on_ink = if relative_luminance(accent_ui) > 0.36 {
                Color32::from_rgb(0x10, 0x12, 0x16)
            } else {
                Color32::WHITE
            };
            // Keep dark surfaces pure Obsidian-Graphite Hybrid (Focused Signals Only: never tint surfaces muddy).
            Palette {
                frame_bg: Color32::from_rgb(0x12, 0x14, 0x18),
                canvas: Color32::from_rgb(0x0E, 0x10, 0x13),
                surface: Color32::from_rgb(0x25, 0x29, 0x30),
                surface_hover: Color32::from_rgb(0x2E, 0x33, 0x3C),
                surface_active: Color32::from_rgb(0x2A, 0x2F, 0x38),
                surface_elevated: Color32::from_rgb(0x1C, 0x1F, 0x24),
                border: Color32::from_rgb(0x2F, 0x34, 0x3E),
                hairline: Color32::from_rgb(0x23, 0x27, 0x2F),
                ink: Color32::from_rgb(0xF4, 0xF6, 0xFA),
                ink_muted: Color32::from_rgb(0x97, 0xA0, 0xAE),
                accent: accent_ui,
                accent_soft: Color32::from_rgba_unmultiplied(accent_ui.r(), accent_ui.g(), accent_ui.b(), 46),
                accent_on: on_ink,
                tab_active_bg: Color32::from_rgb(0x2A, 0x2F, 0x38),
                handle_col: Color32::from_rgb(0x97, 0xA0, 0xAE),
                shield_green: Color32::from_rgb(0x3D, 0xCF, 0x91),
                warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
                error: Color32::from_rgb(0xF4, 0x6A, 0x72),
                close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
                button_material: ButtonMaterialStyle::LiquidGlass,
                clear_lens: false,
            }
        }
    }
}

pub fn palette_with_custom_parts(
    mode: ThemeMode,
    accent: AccentTheme,
    accent_hex: &str,
    sidebar_hex: &str,
    tab_hex: &str,
    handle_hex: &str,
) -> Palette {
    let mut p = palette_with_custom(mode, accent, accent_hex);
    let is_dark = matches!(mode, ThemeMode::Ink);
    if let Some([r, g, b]) = parse_hex_rgb(sidebar_hex) {
        let raw_sb = Color32::from_rgb(r, g, b);
        if is_dark {
            let sb = adapt_color_for_dark_surface(raw_sb, 0.085);
            p.frame_bg = sb;
            p.surface = lerp_color(sb, Color32::from_rgb(0x2D, 0x32, 0x3C), 0.62);
            p.surface_hover = lerp_color(p.surface, Color32::WHITE, 0.06);
            p.border = lerp_color(sb, Color32::from_rgb(0x46, 0x4E, 0x5E), 0.50);
            p.hairline = lerp_color(sb, Color32::from_rgb(0x36, 0x3C, 0x48), 0.42);
        } else {
            p.frame_bg = raw_sb;
            p.surface = lerp_color(raw_sb, Color32::from_rgb(0x14, 0x1A, 0x28), 0.06);
            p.surface_hover = lerp_color(raw_sb, Color32::from_rgb(0x14, 0x1A, 0x28), 0.10);
            p.border = lerp_color(raw_sb, Color32::from_rgb(0x14, 0x1A, 0x28), 0.16);
            p.hairline = lerp_color(raw_sb, Color32::from_rgb(0x14, 0x1A, 0x28), 0.11);
        }
    }
    if let Some([r, g, b]) = parse_hex_rgb(tab_hex) {
        let raw_tb = Color32::from_rgb(r, g, b);
        p.tab_active_bg = if is_dark {
            adapt_color_for_dark_surface(raw_tb, 0.19)
        } else {
            raw_tb
        };
        p.surface_active = p.tab_active_bg;
    } else {
        p.tab_active_bg = p.surface_active;
    }
    if let Some([r, g, b]) = parse_hex_rgb(handle_hex) {
        let hc = Color32::from_rgb(r, g, b);
        p.handle_col = if is_dark && relative_luminance(hc) < 0.22 {
            lerp_color(hc, Color32::from_rgb(0xC6, 0xCE, 0xDC), 0.65)
        } else {
            hc
        };
    } else {
        p.handle_col = p.ink_muted;
    }
    p
}

pub fn border_rgb_with_custom(mode: ThemeMode, accent: AccentTheme, custom_hex: &str) -> [u8; 3] {
    let b = palette_with_custom(mode, accent, custom_hex).border;
    [b.r(), b.g(), b.b()]
}

#[allow(dead_code)]
pub fn border_rgb(mode: ThemeMode, accent: AccentTheme) -> [u8; 3] {
    let b = palette(mode, accent).border;
    [b.r(), b.g(), b.b()]
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let u = t.clamp(0.0, 1.0);
    // Preserve the visible color's RGB when fading from/to TRANSPARENT so hover fades never flash dark gray.
    let (ar, ag, ab) = if a.a() == 0 {
        (b.r(), b.g(), b.b())
    } else {
        (a.r(), a.g(), a.b())
    };
    let (br, bg, bb) = if b.a() == 0 {
        (a.r(), a.g(), a.b())
    } else {
        (b.r(), b.g(), b.b())
    };
    let mix = |x: u8, y: u8| -> u8 { ((x as f32) + ((y as f32) - (x as f32)) * u).round() as u8 };
    Color32::from_rgba_unmultiplied(
        mix(ar, br),
        mix(ag, bg),
        mix(ab, bb),
        mix(a.a(), b.a()),
    )
}

/// Elevated rounded surface with a soft 2-layer downward offset shadow (never a muddy halo).
pub fn paint_elevated_pill_with_stroke(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    fill: Color32,
    border: Color32,
    stroke_width: f32,
    shadow_alpha: f32,
) {
    let s = shadow_alpha.clamp(0.0, 1.0);
    if s > 0.01 {
        let outer = rect.translate(egui::vec2(0.0, 4.0)).expand2(egui::vec2(1.5, 1.5));
        let outer_a = (s * 16.0).round() as u8;
        painter.rect_filled(
            outer,
            radius + 1.5,
            Color32::from_rgba_unmultiplied(0x0E, 0x15, 0x24, outer_a),
        );
        let inner = rect.translate(egui::vec2(0.0, 1.5)).expand2(egui::vec2(0.25, 0.25));
        let inner_a = (s * 20.0).round() as u8;
        painter.rect_filled(
            inner,
            radius + 0.5,
            Color32::from_rgba_unmultiplied(0x0E, 0x15, 0x24, inner_a),
        );
    }
    painter.rect_filled(rect, radius, fill);
    if stroke_width > 0.0 {
        painter.rect_stroke(rect, radius, Stroke::new(stroke_width, border), egui::StrokeKind::Inside);
    }
}

pub fn paint_elevated_pill(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    fill: Color32,
    border: Color32,
    shadow_alpha: f32,
) {
    paint_elevated_pill_with_stroke(painter, rect, radius, fill, border, 1.0, shadow_alpha);
}

/// GPU-interpolated vertical 3-stop gradient quad using `egui::Mesh` (zero stepped bands).
fn paint_vertical_gradient_mesh(
    painter: &egui::Painter,
    rect: Rect,
    top_col: Color32,
    mid_col: Color32,
    bot_col: Color32,
) {
    if rect.width() <= 0.5 || rect.height() <= 0.5 {
        return;
    }
    let mid_y = rect.center().y;
    let mut mesh = egui::Mesh::default();
    let idx = mesh.vertices.len() as u32;
    mesh.colored_vertex(rect.left_top(), top_col);
    mesh.colored_vertex(rect.right_top(), top_col);
    mesh.colored_vertex(egui::pos2(rect.left(), mid_y), mid_col);
    mesh.colored_vertex(egui::pos2(rect.right(), mid_y), mid_col);
    mesh.colored_vertex(rect.left_bottom(), bot_col);
    mesh.colored_vertex(rect.right_bottom(), bot_col);
    mesh.add_triangle(idx, idx + 1, idx + 2);
    mesh.add_triangle(idx + 1, idx + 3, idx + 2);
    mesh.add_triangle(idx + 2, idx + 3, idx + 4);
    mesh.add_triangle(idx + 3, idx + 5, idx + 4);
    painter.add(egui::Shape::mesh(mesh));
}

/// GPU-shaded atmospheric ambient backdrop for Sidebar, Hover Rail, and Settings chrome.
/// Renders the approved dark aurora-glass backdrop for `Liquid Glass`, frosted bokeh bleed for
/// `Acrylic`, and calm single-tone ambient luminance for `Mica`.
pub fn paint_window_ambient_backdrop(
    painter: &egui::Painter,
    rect: Rect,
    p: Palette,
    style: WindowSurfaceStyle,
) {
    let dark = p.is_dark();
    let cp = painter.with_clip_rect(rect);
    match style {
        WindowSurfaceStyle::LiquidGlass => {
            if p.clear_lens {
                // Experimental Clear Lens: ultra-clear crystal base with subtle optical caustic sheen
                let (top, mid, bot, lip_a, c1, c2) = if dark {
                    (
                        Color32::from_rgb(0x0D, 0x11, 0x1C),
                        Color32::from_rgb(0x14, 0x1A, 0x29),
                        Color32::from_rgb(0x0B, 0x0F, 0x19),
                        90u8,
                        Color32::from_rgba_unmultiplied(0x9E, 0xF7, 0xED, 22),
                        Color32::from_rgba_unmultiplied(0xFF, 0xC1, 0xB1, 16),
                    )
                } else {
                    (
                        Color32::from_rgb(0xE8, 0xF0, 0xFA),
                        Color32::from_rgb(0xF3, 0xF7, 0xFD),
                        Color32::from_rgb(0xE4, 0xED, 0xF8),
                        235u8,
                        Color32::from_rgba_unmultiplied(0x9E, 0xF7, 0xED, 32),
                        Color32::from_rgba_unmultiplied(0xFF, 0xC1, 0xB1, 22),
                    )
                };
                paint_vertical_gradient_mesh(&cp, rect, top, mid, bot);
                cp.circle_filled(
                    egui::pos2(rect.min.x + rect.width() * 0.16, rect.min.y + rect.height() * 0.14),
                    rect.width().max(220.0) * 0.48,
                    c1,
                );
                cp.circle_filled(
                    egui::pos2(rect.max.x - rect.width() * 0.14, rect.max.y - rect.height() * 0.16),
                    rect.width().max(220.0) * 0.44,
                    c2,
                );
                cp.line_segment(
                    [egui::pos2(rect.min.x, rect.min.y + 0.5), egui::pos2(rect.max.x, rect.min.y + 0.5)],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, lip_a)),
                );
            } else if dark {
                // Dark Smoked Crystal: calm obsidian-graphite smoked glass (zero cyan/teal wall)
                let top = Color32::from_rgb(0x11, 0x15, 0x20);
                let mid = Color32::from_rgb(0x16, 0x1B, 0x29);
                let bot = Color32::from_rgb(0x0F, 0x13, 0x1D);
                paint_vertical_gradient_mesh(&cp, rect, top, mid, bot);
                cp.line_segment(
                    [egui::pos2(rect.min.x, rect.min.y + 0.5), egui::pos2(rect.max.x, rect.min.y + 0.5)],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 48)),
                );
            } else {
                // Light Frosted Crystal: calm luminous daylight crystal mist matching briefing cards
                let top = Color32::from_rgb(0xEB, 0xF0, 0xF8);
                let mid = Color32::from_rgb(0xF4, 0xF7, 0xFC);
                let bot = Color32::from_rgb(0xE8, 0xEE, 0xF7);
                paint_vertical_gradient_mesh(&cp, rect, top, mid, bot);
                cp.line_segment(
                    [egui::pos2(rect.min.x, rect.min.y + 0.5), egui::pos2(rect.max.x, rect.min.y + 0.5)],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 230)),
                );
            }
        }
        WindowSurfaceStyle::Glass => {
            // Approved Mockup 3 (Mica): calm single-tone ambient luminance drift (zero bokeh noise)
            let top = if dark {
                Color32::from_rgb(0x1A, 0x1F, 0x29)
            } else {
                Color32::from_rgb(0xE8, 0xEE, 0xF6)
            };
            let bot = if dark {
                Color32::from_rgb(0x14, 0x18, 0x20)
            } else {
                Color32::from_rgb(0xED, 0xF2, 0xF8)
            };
            paint_vertical_gradient_mesh(&cp, rect, top, p.frame_bg, bot);
        }
        WindowSurfaceStyle::MaterialYou => {
            let top = lerp_color(p.frame_bg, p.accent, if dark { 0.14 } else { 0.08 });
            let bot = lerp_color(p.frame_bg, p.accent, if dark { 0.05 } else { 0.03 });
            paint_vertical_gradient_mesh(&cp, rect, top, p.frame_bg, bot);
        }
        WindowSurfaceStyle::Transparent => {
            // Approved Mockup 2 (Acrylic): frosted desktop indigo/emerald bokeh bleed + luminosity wash
            let top = if dark {
                Color32::from_rgb(0x16, 0x1D, 0x2B)
            } else {
                Color32::from_rgb(0xE4, 0xED, 0xF7)
            };
            let bot = if dark {
                Color32::from_rgb(0x11, 0x16, 0x22)
            } else {
                Color32::from_rgb(0xDC, 0xE7, 0xF4)
            };
            paint_vertical_gradient_mesh(&cp, rect, top, p.frame_bg, bot);
            cp.circle_filled(
                egui::pos2(rect.min.x + rect.width() * 0.22, rect.min.y + rect.height() * 0.30),
                rect.width().max(240.0) * 0.50,
                Color32::from_rgba_unmultiplied(0x4F, 0x46, 0xE5, if dark { 32 } else { 26 }),
            );
            cp.circle_filled(
                egui::pos2(rect.max.x - rect.width() * 0.18, rect.max.y - rect.height() * 0.22),
                rect.width().max(240.0) * 0.52,
                Color32::from_rgba_unmultiplied(0x0D, 0x94, 0x88, if dark { 28 } else { 22 }),
            );
            cp.rect_filled(
                rect,
                0.0,
                if dark {
                    Color32::from_rgba_unmultiplied(20, 25, 36, 175)
                } else {
                    Color32::from_rgba_unmultiplied(244, 248, 255, 175)
                },
            );
            cp.line_segment(
                [egui::pos2(rect.min.x, rect.min.y + 0.5), egui::pos2(rect.max.x, rect.min.y + 0.5)],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, if dark { 42 } else { 215 })),
            );
        }
        WindowSurfaceStyle::Opaque => {}
    }
}

/// Builds a GPU-interpolated closed perimeter strip mesh for Liquid Glass directional Fresnel
/// specular rim lighting (`L = (-0.6, -0.8)`) and subtle inner concave bevel shoulder.
fn build_liquid_glass_fresnel_rim_mesh(
    rect: Rect,
    radius: f32,
    primary: bool,
    hover_t: f32,
    dark: bool,
) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    if rect.width() <= 4.0 || rect.height() <= 4.0 {
        return mesh;
    }
    let r = radius.clamp(1.0, rect.width().min(rect.height()) * 0.5);
    let segs: usize = 8;
    let corners = [
        (egui::pos2(rect.max.x - r, rect.min.y + r), -std::f32::consts::FRAC_PI_2, 0.0_f32),
        (egui::pos2(rect.max.x - r, rect.max.y - r), 0.0_f32, std::f32::consts::FRAC_PI_2),
        (egui::pos2(rect.min.x + r, rect.max.y - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (
            egui::pos2(rect.min.x + r, rect.min.y + r),
            std::f32::consts::PI,
            std::f32::consts::PI + std::f32::consts::FRAC_PI_2,
        ),
    ];

    let mut pts: Vec<(egui::Pos2, egui::Vec2)> = Vec::with_capacity(corners.len() * (segs + 1));
    for (center, a0, a1) in corners {
        for s in 0..=segs {
            let t = s as f32 / segs as f32;
            let a = a0 + (a1 - a0) * t;
            let n = egui::vec2(a.cos(), a.sin());
            pts.push((center + n * r, n));
        }
    }
    let n_pts = pts.len();
    if n_pts < 4 {
        return mesh;
    }

    let rim_w = 1.45_f32.min(rect.height() * 0.16);
    let base_gain = if primary {
        0.92_f32
    } else if dark {
        0.74_f32
    } else {
        0.62_f32
    };
    let (cr, cg, cb) = if primary {
        (236u8, 246u8, 255u8)
    } else {
        (255u8, 255u8, 255u8)
    };

    // Pass 1: 1.45px directional Fresnel rim along perimeter
    let rim_base = mesh.vertices.len() as u32;
    for &(pos, n) in &pts {
        let dot_l = n.x * -0.6 + n.y * -0.8;
        let key = dot_l.max(0.0);
        let bounce = (-dot_l).max(0.0);
        let lum = (0.24 + 0.56 * key * key + 0.16 * bounce.powf(1.5) + hover_t * 0.14).clamp(0.0, 1.0);
        let a = (lum * base_gain * 255.0).round().clamp(0.0, 255.0) as u8;
        mesh.colored_vertex(pos, Color32::from_rgba_unmultiplied(cr, cg, cb, a));
        mesh.colored_vertex(pos - n * rim_w, Color32::from_rgba_unmultiplied(cr, cg, cb, 0));
    }
    for i in 0..n_pts {
        let j = (i + 1) % n_pts;
        let o0 = rim_base + (i * 2) as u32;
        let i0 = o0 + 1;
        let o1 = rim_base + (j * 2) as u32;
        let i1 = o1 + 1;
        mesh.add_triangle(o0, o1, i0);
        mesh.add_triangle(o1, i1, i0);
    }

    // Pass 2: Subtle inner concave bevel counter-curve shoulder (inset 2.4..5.4px)
    if rect.height() >= 18.0 && rect.width() >= 18.0 {
        let sh_out = 2.4_f32.min(rect.height() * 0.18);
        let sh_in = (sh_out + 3.0).min(rect.height() * 0.34);
        let sh_base = mesh.vertices.len() as u32;
        for &(pos, n) in &pts {
            let dot_l = n.x * -0.6 + n.y * -0.8;
            let key = dot_l.max(0.0);
            let sa = (key * key * (if primary { 38.0 } else { 24.0 } + hover_t * 14.0))
                .round()
                .clamp(0.0, 255.0) as u8;
            mesh.colored_vertex(pos - n * sh_out, Color32::from_rgba_unmultiplied(cr, cg, cb, sa));
            mesh.colored_vertex(pos - n * sh_in, Color32::from_rgba_unmultiplied(cr, cg, cb, 0));
        }
        for i in 0..n_pts {
            let j = (i + 1) % n_pts;
            let o0 = sh_base + (i * 2) as u32;
            let i0 = o0 + 1;
            let o1 = sh_base + (j * 2) as u32;
            let i1 = o1 + 1;
            mesh.add_triangle(o0, o1, i0);
            mesh.add_triangle(o1, i1, i0);
        }
    }
    mesh
}

fn paint_liquid_glass_fresnel_rim(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    primary: bool,
    hover_t: f32,
    dark: bool,
) {
    let mesh = build_liquid_glass_fresnel_rim_mesh(rect, radius, primary, hover_t, dark);
    if !mesh.indices.is_empty() {
        painter.add(egui::Shape::mesh(mesh));
    }
}

fn paint_ellipse_stroke(
    painter: &egui::Painter,
    center: egui::Pos2,
    rx: f32,
    ry: f32,
    stroke: Stroke,
) {
    if rx <= 0.5 || ry <= 0.5 || stroke.color.a() == 0 {
        return;
    }
    let segs = 32usize;
    let mut pts = Vec::with_capacity(segs);
    for i in 0..segs {
        let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
        pts.push(egui::pos2(center.x + a.cos() * rx, center.y + a.sin() * ry));
    }
    painter.add(egui::Shape::closed_line(pts, stroke));
}

/// Optional subtle tiled physical noise pass for Windows Acrylic surfaces.
pub fn paint_acrylic_noise_overlay(
    painter: &egui::Painter,
    rect: Rect,
    noise_tex: egui::TextureId,
) {
    let uv = Rect::from_min_max(
        egui::pos2(0.0, 0.0),
        egui::pos2((rect.width() / 64.0).max(0.1), (rect.height() / 64.0).max(0.1)),
    );
    painter.image(noise_tex, rect, uv, Color32::from_rgba_unmultiplied(255, 255, 255, 200));
}

/// System-wide button & floating capsule material shader driven by `p.button_material`.
/// Renders 4 unmistakably distinct finishes across Light and Dark modes:
/// - `LiquidGlass`: GPU-interpolated refractive dome mesh, Fresnel key-light sweep, chromatic rim shimmer
/// - `WindowsFluent`: crisp 6px WinUI elevation with directional top highlight & deeper bottom bevel
/// - `OpaqueMatte`: quiet matte surface with zero shadow/sheen and sharp hairline border
/// - `MaterialYou`: softened pill-rounded tonal container tinted by active accent, zero harsh resting stroke
pub fn paint_material_surface(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    p: Palette,
    primary: bool,
    hover_t: f32,
    pressed: bool,
) {
    let dark = p.is_dark();
    let ht = hover_t.clamp(0.0, 1.0);
    let max_r = rect.height() * 0.5;
    let is_capsule = radius >= max_r - 0.5 || radius >= 18.0;
    let r = match p.button_material {
        ButtonMaterialStyle::WindowsMica | ButtonMaterialStyle::WindowsFluent => {
            if is_capsule { max_r } else { 6.0_f32.min(max_r) }
        }
        ButtonMaterialStyle::OpaqueMatte => {
            if is_capsule { max_r } else { radius.min(8.0).min(max_r) }
        }
        ButtonMaterialStyle::MaterialYou => {
            if is_capsule { max_r } else { (radius + 4.0).min(max_r) }
        }
        ButtonMaterialStyle::LiquidGlass => {
            if is_capsule { max_r } else { radius.max(9.0).min(max_r) }
        }
    };
    let inset_h = (r * 0.58).clamp(4.0, 16.0).min(rect.width() * 0.25);

    match p.button_material {
        ButtonMaterialStyle::LiquidGlass => {
            // Pure unblended Liquid Glass: Frosted Crystal (Light), Smoked Crystal (Dark), Clear Lens (Experimental)
            let r_lg = if is_capsule { max_r } else { radius.max(10.0).min(max_r) };
            let cp = painter.with_clip_rect(rect);
            if primary {
                let tint_rgb = p.accent;
                let fill_a = if pressed {
                    206u8
                } else if p.clear_lens {
                    (156.0 + ht * 32.0).round().min(212.0) as u8
                } else {
                    (208.0 + ht * 24.0).round().min(242.0) as u8
                };
                painter.rect_filled(
                    rect,
                    r_lg,
                    Color32::from_rgba_unmultiplied(tint_rgb.r(), tint_rgb.g(), tint_rgb.b(), fill_a),
                );
                let sheen_r = Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.max.x, rect.min.y + rect.height() * 0.42),
                );
                paint_vertical_gradient_mesh(
                    &cp,
                    sheen_r,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 64),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 16),
                    Color32::TRANSPARENT,
                );
                paint_liquid_glass_fresnel_rim(
                    painter,
                    rect,
                    r_lg,
                    true,
                    if p.clear_lens { ht.max(0.45) } else { ht },
                    dark,
                );
            } else if p.clear_lens {
                // Experimental Clear Lens: ultra-clear glass with boosted specular Fresnel rim
                let fill = if dark {
                    let a = if pressed { 44u8 } else { (20.0 + ht * 18.0).round() as u8 };
                    Color32::from_rgba_unmultiplied(255, 255, 255, a)
                } else {
                    let a = if pressed { 118u8 } else { (72.0 + ht * 42.0).round() as u8 };
                    Color32::from_rgba_unmultiplied(255, 255, 255, a)
                };
                painter.rect_filled(rect, r_lg, fill);
                let outer_rim = if dark {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 48)
                } else {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 190)
                };
                painter.rect_stroke(rect, r_lg, Stroke::new(1.0_f32, outer_rim), egui::StrokeKind::Inside);
                paint_liquid_glass_fresnel_rim(painter, rect, r_lg, false, ht.max(0.45), dark);
            } else if dark {
                // Dark Smoked Crystal secondary control
                let base_a = if pressed {
                    58u8
                } else {
                    (24.0 + ht * 20.0).round() as u8
                };
                painter.rect_filled(
                    rect,
                    r_lg,
                    Color32::from_rgba_unmultiplied(255, 255, 255, base_a),
                );
                let sheen_r = Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.max.x, rect.min.y + rect.height() * 0.36),
                );
                paint_vertical_gradient_mesh(
                    &cp,
                    sheen_r,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 30),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 6),
                    Color32::TRANSPARENT,
                );
                paint_liquid_glass_fresnel_rim(painter, rect, r_lg, false, ht, true);
            } else {
                // Light Frosted Crystal secondary control (matches green-circled briefing cards)
                let base_a = if pressed {
                    236u8
                } else {
                    (168.0 + ht * 54.0).round().min(228.0) as u8
                };
                painter.rect_filled(
                    rect,
                    r_lg,
                    Color32::from_rgba_unmultiplied(255, 255, 255, base_a),
                );
                let sheen_r = Rect::from_min_max(
                    rect.min,
                    egui::pos2(rect.max.x, rect.min.y + rect.height() * 0.38),
                );
                paint_vertical_gradient_mesh(
                    &cp,
                    sheen_r,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 110),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 18),
                    Color32::TRANSPARENT,
                );
                painter.rect_stroke(
                    rect,
                    r_lg,
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(15, 23, 42, 26)),
                    egui::StrokeKind::Inside,
                );
                paint_liquid_glass_fresnel_rim(painter, rect, r_lg, false, ht, false);
            }
        }
        ButtonMaterialStyle::WindowsMica => {
            // Approved Mockup 3 (Mica): calm layered surface, crisp hairline border, zero drop shadow
            let body = if primary {
                let b = lerp_color(p.accent, Color32::WHITE, ht * 0.10);
                if pressed { lerp_color(b, Color32::BLACK, 0.08) } else { b }
            } else {
                let base = if dark {
                    Color32::from_rgb(0x27, 0x2D, 0x38)
                } else {
                    Color32::WHITE
                };
                let hov = lerp_color(base, p.surface_hover, ht);
                if pressed { lerp_color(hov, p.frame_bg, 0.14) } else { hov }
            };
            painter.rect_filled(rect, r, body);
            let rim = if primary {
                Color32::from_rgba_unmultiplied(255, 255, 255, 36)
            } else {
                lerp_color(p.border, p.accent.gamma_multiply(0.45), ht * 0.5)
            };
            painter.rect_stroke(rect, r, Stroke::new(1.0_f32, rim), egui::StrokeKind::Inside);
            if !primary {
                painter.line_segment(
                    [egui::pos2(rect.min.x + inset_h * 0.6, rect.min.y + 1.0), egui::pos2(rect.max.x - inset_h * 0.6, rect.min.y + 1.0)],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, if dark { 24 } else { 180 })),
                );
            }
        }
        ButtonMaterialStyle::WindowsFluent => {
            // Approved Mockup 2 (Acrylic): frosted translucent control with crisp top highlight (zero dark bottom bevel)
            let body = if primary {
                let b = lerp_color(p.accent, Color32::WHITE, ht * 0.12);
                if pressed { lerp_color(b, Color32::BLACK, 0.09) } else { b }
            } else if dark {
                let base = Color32::from_rgba_unmultiplied(42, 50, 64, (182.0 + ht * 28.0) as u8);
                if pressed { Color32::from_rgba_unmultiplied(52, 62, 78, 210) } else { base }
            } else {
                let base = Color32::from_rgba_unmultiplied(255, 255, 255, (192.0 + ht * 32.0) as u8);
                if pressed { Color32::from_rgba_unmultiplied(238, 244, 252, 224) } else { base }
            };
            painter.rect_filled(rect, r, body);
            let rim = if primary {
                Color32::from_rgba_unmultiplied(255, 255, 255, 68)
            } else if dark {
                lerp_color(Color32::from_rgba_unmultiplied(255, 255, 255, 38), p.accent.gamma_multiply(0.60), ht * 0.5)
            } else {
                lerp_color(p.border, p.accent.gamma_multiply(0.55), ht * 0.5)
            };
            painter.rect_stroke(rect, r, Stroke::new(1.0_f32, rim), egui::StrokeKind::Inside);
            painter.line_segment(
                [egui::pos2(rect.min.x + inset_h * 0.6, rect.min.y + 1.0), egui::pos2(rect.max.x - inset_h * 0.6, rect.min.y + 1.0)],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, if dark { 48 } else { 220 })),
            );
        }
        ButtonMaterialStyle::OpaqueMatte => {
            // Quiet flat matte: zero shadow, zero sheen, sharp hairline border
            let body = if primary {
                let b = lerp_color(p.accent, Color32::WHITE, ht * 0.08);
                if pressed { lerp_color(b, Color32::BLACK, 0.10) } else { b }
            } else {
                let base = if dark { p.surface } else { p.surface_elevated };
                let hov = lerp_color(base, p.surface_hover, ht);
                if pressed { lerp_color(hov, p.canvas, 0.12) } else { hov }
            };
            painter.rect_filled(rect, r, body);
            let border = if primary {
                p.accent
            } else {
                lerp_color(p.border, p.accent.gamma_multiply(0.55), ht * 0.65)
            };
            painter.rect_stroke(rect, r, Stroke::new(1.0_f32, border), egui::StrokeKind::Inside);
        }
        ButtonMaterialStyle::MaterialYou => {
            // Expressive tonal container tinted by active accent, pill-softened, zero harsh resting stroke
            if primary {
                painter.rect_filled(
                    rect.translate(egui::vec2(0.0, 2.0)).expand2(egui::vec2(1.0, 0.8)),
                    r + 1.0,
                    Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), if dark { 52 } else { 36 }),
                );
            }
            let body = if primary {
                let b = lerp_color(p.accent, Color32::WHITE, ht * 0.14);
                if pressed { lerp_color(b, Color32::BLACK, 0.08) } else { b }
            } else {
                let base_mix = if dark { 0.26 } else { 0.14 };
                let hov_mix = if dark { 0.36 } else { 0.22 };
                let mix = base_mix + (hov_mix - base_mix) * ht;
                let tonal = lerp_color(p.surface, p.accent, mix);
                if pressed { lerp_color(tonal, p.accent, 0.10) } else { tonal }
            };
            painter.rect_filled(rect, r, body);
            if ht > 0.05 && !primary {
                painter.rect_stroke(
                    rect,
                    r,
                    Stroke::new(1.0_f32, p.accent.gamma_multiply(0.32 * ht)),
                    egui::StrokeKind::Inside,
                );
            }
        }
    }
}

/// Harmonizes cards, panels, and dock containers with the active `ButtonMaterialStyle`.
pub fn paint_material_card(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    p: Palette,
    elevated: bool,
) {
    let dark = p.is_dark();
    let base_fill = if elevated { p.surface_elevated } else { p.surface };
    let r = match p.button_material {
        ButtonMaterialStyle::WindowsMica | ButtonMaterialStyle::WindowsFluent => radius.min(8.0),
        ButtonMaterialStyle::MaterialYou => radius.max(14.0),
        ButtonMaterialStyle::OpaqueMatte => radius.min(12.0),
        ButtonMaterialStyle::LiquidGlass => radius.max(12.0),
    };
    let _inset_h = (r * 0.65).clamp(6.0, 18.0).min(rect.width() * 0.25);

    match p.button_material {
        ButtonMaterialStyle::LiquidGlass => {
            if p.clear_lens {
                let fill = if dark {
                    Color32::from_rgba_unmultiplied(18, 22, 34, 96)
                } else {
                    Color32::from_rgba_unmultiplied(255, 255, 255, 92)
                };
                painter.rect_filled(rect, r, fill);
                // Subtle caustic edge tint (cyan top-left, peach bottom-right)
                painter.line_segment(
                    [egui::pos2(rect.min.x + r * 0.6, rect.min.y + 1.0), egui::pos2(rect.max.x - r * 0.6, rect.min.y + 1.0)],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0x9E, 0xF7, 0xED, if dark { 64 } else { 96 })),
                );
                painter.line_segment(
                    [egui::pos2(rect.min.x + r * 0.6, rect.max.y - 1.0), egui::pos2(rect.max.x - r * 0.6, rect.max.y - 1.0)],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0xFF, 0xC1, 0xB1, if dark { 42 } else { 64 })),
                );
                paint_liquid_glass_fresnel_rim(painter, rect, r, false, 0.52, dark);
            } else if dark {
                let fill = Color32::from_rgba_unmultiplied(18, 22, 34, 192);
                painter.rect_filled(rect, r, fill);
                painter.rect_filled(rect, r, Color32::from_rgba_unmultiplied(255, 255, 255, 10));
                paint_liquid_glass_fresnel_rim(painter, rect, r, false, 0.14, true);
            } else {
                // Light Frosted Crystal card matching the green-circled briefing cards (0.82 opacity)
                let outer = rect.translate(egui::vec2(0.0, 4.0)).expand2(egui::vec2(1.0, 1.0));
                painter.rect_filled(outer, r + 1.0, Color32::from_rgba_unmultiplied(0x0E, 0x15, 0x24, 16));
                let fill = Color32::from_rgba_unmultiplied(255, 255, 255, 210);
                painter.rect_filled(rect, r, fill);
                painter.rect_stroke(
                    rect,
                    r,
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(15, 23, 42, 20)),
                    egui::StrokeKind::Inside,
                );
                painter.line_segment(
                    [egui::pos2(rect.min.x + r * 0.6, rect.min.y + 1.0), egui::pos2(rect.max.x - r * 0.6, rect.min.y + 1.0)],
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 232)),
                );
                paint_liquid_glass_fresnel_rim(painter, rect, r, false, 0.12, false);
            }
        }
        ButtonMaterialStyle::WindowsMica => {
            let fill = if dark {
                Color32::from_rgb(0x20, 0x25, 0x30)
            } else {
                Color32::WHITE
            };
            painter.rect_filled(rect, r, fill);
            painter.rect_stroke(rect, r, Stroke::new(1.0_f32, p.hairline), egui::StrokeKind::Inside);
        }
        ButtonMaterialStyle::WindowsFluent => {
            let fill = if dark {
                Color32::from_rgba_unmultiplied(30, 36, 48, 200)
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 208)
            };
            painter.rect_filled(rect, r, fill);
            painter.rect_stroke(
                rect,
                r,
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, if dark { 38 } else { 195 })),
                egui::StrokeKind::Inside,
            );
        }
        ButtonMaterialStyle::OpaqueMatte => {
            painter.rect_filled(rect, r, base_fill);
            painter.rect_stroke(rect, r, Stroke::new(1.0_f32, p.border), egui::StrokeKind::Inside);
        }
        ButtonMaterialStyle::MaterialYou => {
            let fill = lerp_color(base_fill, p.accent, if dark { 0.11 } else { 0.06 });
            painter.rect_filled(rect, r, fill);
            painter.rect_stroke(
                rect,
                r,
                Stroke::new(1.0_f32, lerp_color(p.hairline, p.accent, 0.18)),
                egui::StrokeKind::Inside,
            );
        }
    }
}

/// Click-origin refractive press wave for Liquid Glass buttons (`shade-glass-button-press` physics).
pub fn paint_press_wave(
    painter: &egui::Painter,
    ctx: &egui::Context,
    id: egui::Id,
    rect: Rect,
    radius: f32,
    resp: &egui::Response,
    p: Palette,
) {
    if p.button_material != ButtonMaterialStyle::LiquidGlass || crate::motion::is_reduce_motion() {
        return;
    }
    let state_id = id.with("vane_lg_wave");
    if resp.clicked() || (resp.is_pointer_button_down_on() && ctx.input(|i| i.pointer.primary_pressed())) {
        let origin = resp
            .interact_pointer_pos()
            .unwrap_or_else(|| rect.center());
        ctx.data_mut(|d| {
            d.insert_temp(state_id, (origin, std::time::Instant::now()));
        });
    }
    let active: Option<(egui::Pos2, std::time::Instant)> = ctx.data(|d| d.get_temp(state_id));
    if let Some((origin, started)) = active {
        let elapsed = started.elapsed().as_secs_f32();
        let dur = 0.82_f32;
        if elapsed >= dur {
            ctx.data_mut(|d| {
                d.remove::<(egui::Pos2, std::time::Instant)>(state_id);
            });
            return;
        }
        let t = (elapsed / dur).clamp(0.0, 1.0);
        // REA shade-glass-button-press elliptical dual crest + trailing wake physics (aspect = 1.22)
        let aspect = 1.22_f32;
        let reach_x = (origin.x - rect.min.x).max(rect.max.x - origin.x);
        let reach_y = (origin.y - rect.min.y).max(rect.max.y - origin.y) * aspect;
        let reach = reach_x.hypot(reach_y);
        let front = (1.0 - (1.0 - t).powf(1.65)) * (reach + 36.0);
        let crest_fade = 1.0 - ((t - 0.70) / 0.30).clamp(0.0, 1.0);
        let crest_smooth = crest_fade * crest_fade * (3.0 - 2.0 * crest_fade);
        let wake_fade = (1.0 - t).clamp(0.0, 1.0);
        let crest_a = (crest_smooth * (1.0 - t * 0.45) * 116.0).round() as u8;
        let wake_rx = (front - 22.0).max(2.0);
        let wake_a = (wake_fade * 46.0).round() as u8;
        let cp = painter.with_clip_rect(rect.shrink(0.8));
        // Trailing wake ring
        paint_ellipse_stroke(
            &cp,
            origin,
            wake_rx,
            wake_rx / aspect,
            Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, wake_a)),
        );
        // Outer cyan (#9EF7ED) + center white crest + inner coral (#FFC1B1) chromatic fringes
        paint_ellipse_stroke(
            &cp,
            origin,
            (front + 1.5).max(3.0),
            (front + 1.5).max(3.0) / aspect,
            Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(0x9E, 0xF7, 0xED, (crest_a as f32 * 0.62) as u8)),
        );
        paint_ellipse_stroke(
            &cp,
            origin,
            front.max(3.0),
            front.max(3.0) / aspect,
            Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, crest_a)),
        );
        paint_ellipse_stroke(
            &cp,
            origin,
            (front - 1.5).max(2.0),
            (front - 1.5).max(2.0) / aspect,
            Stroke::new(1.3_f32, Color32::from_rgba_unmultiplied(0xFF, 0xC1, 0xB1, (crest_a as f32 * 0.52) as u8)),
        );
        // Rim-arrival highlight shimmer as wave crosses the rounded border
        let rim_a = ((1.0 - (t - 0.52).abs() * 2.5).clamp(0.0, 1.0) * 86.0).round() as u8;
        if rim_a > 6 {
            painter.rect_stroke(
                rect,
                radius.min(rect.height() * 0.5),
                Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(255, 255, 255, rim_a)),
                egui::StrokeKind::Inside,
            );
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }
}

fn build_visuals_custom(mode: ThemeMode, accent: AccentTheme, custom_hex: &str) -> Visuals {
    let p = palette_with_custom(mode, accent, custom_hex);
    let mut visuals = match mode {
        ThemeMode::Ink => Visuals::dark(),
        ThemeMode::Paper => Visuals::light(),
    };
    visuals.dark_mode = matches!(mode, ThemeMode::Ink);
    visuals.panel_fill = p.frame_bg;
    visuals.window_fill = p.surface_elevated;
    visuals.extreme_bg_color = p.surface_active;
    visuals.faint_bg_color = p.surface;
    visuals.override_text_color = Some(p.ink);

    let radius = CornerRadius::same(9);

    visuals.widgets.noninteractive.bg_fill = p.frame_bg;
    visuals.widgets.noninteractive.weak_bg_fill = p.frame_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.hairline);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.ink_muted);

    visuals.widgets.inactive.bg_fill = p.surface;
    visuals.widgets.inactive.weak_bg_fill = p.surface;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.inactive.corner_radius = radius;

    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.hovered.corner_radius = radius;

    visuals.widgets.active.bg_fill = p.surface_active;
    visuals.widgets.active.weak_bg_fill = p.surface_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.active.corner_radius = radius;

    visuals.widgets.open.bg_fill = p.surface_hover;
    visuals.widgets.open.weak_bg_fill = p.surface_hover;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.open.corner_radius = radius;

    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);

    visuals
}

fn argb_to_color32(a: Argb) -> Color32 {
    Color32::from_rgb(a.red, a.green, a.blue)
}

/// Computes a full Material You (M3) HCT tonal palette from a seed color via `material-colors`,
/// or applies Liquid Glass specular highlights on top of Vane's base palette.
pub fn palette_with_style(
    mode: ThemeMode,
    accent: AccentTheme,
    custom_hex: &str,
    sidebar_hex: &str,
    tab_hex: &str,
    handle_hex: &str,
    style: WindowSurfaceStyle,
) -> Palette {
    use std::sync::{Mutex, OnceLock};
    #[derive(PartialEq, Eq)]
    struct Key {
        mode: ThemeMode,
        accent: AccentTheme,
        style: WindowSurfaceStyle,
        custom_hex: String,
        sidebar_hex: String,
        tab_hex: String,
        handle_hex: String,
    }
    static CACHE: OnceLock<Mutex<Option<(Key, Palette)>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(None));
    if let Ok(guard) = cache.lock() {
        if let Some((ref k, cached)) = *guard {
            if k.mode == mode
                && k.accent == accent
                && k.style == style
                && k.custom_hex == custom_hex
                && k.sidebar_hex == sidebar_hex
                && k.tab_hex == tab_hex
                && k.handle_hex == handle_hex
            {
                return cached.clone();
            }
        }
    }
    let mut p = palette_with_custom_parts(mode, accent, custom_hex, sidebar_hex, tab_hex, handle_hex);
    let dark = matches!(mode, ThemeMode::Ink);
    match style {
        WindowSurfaceStyle::MaterialYou => {
            let seed_c = p.accent;
            let theme = ThemeBuilder::with_source(Argb::new(255, seed_c.r(), seed_c.g(), seed_c.b()))
                .build();
            let s = if dark { &theme.schemes.dark } else { &theme.schemes.light };
            p.frame_bg = argb_to_color32(s.surface_container);
            p.canvas = argb_to_color32(s.surface);
            p.surface = argb_to_color32(s.surface_container_low);
            p.surface_hover = argb_to_color32(s.surface_container_high);
            p.surface_active = argb_to_color32(s.primary_container);
            p.surface_elevated = argb_to_color32(s.surface_container_lowest);
            p.border = argb_to_color32(s.outline_variant);
            p.hairline = argb_to_color32(s.outline_variant);
            p.ink = argb_to_color32(s.on_surface);
            p.ink_muted = argb_to_color32(s.on_surface_variant);
            p.accent = argb_to_color32(s.primary);
            p.accent_on = argb_to_color32(s.on_primary);
            p.accent_soft = Color32::from_rgba_unmultiplied(p.accent.r(), p.accent.g(), p.accent.b(), if dark { 52 } else { 36 });
            p.tab_active_bg = argb_to_color32(s.secondary_container);
            p.handle_col = argb_to_color32(s.outline);
        }
        WindowSurfaceStyle::LiquidGlass => {
            // Pure calibrated unblended Liquid Glass palette (never blends Browser Colors & Themes):
            // Light = Frosted Crystal (matches briefing cards), Dark = Smoked Crystal.
            if dark {
                p.frame_bg = Color32::from_rgb(0x12, 0x16, 0x22);
                p.canvas = Color32::from_rgb(0x0B, 0x0E, 0x16);
                p.surface = Color32::from_rgb(0x1B, 0x21, 0x30);
                p.surface_hover = Color32::from_rgb(0x24, 0x2B, 0x3E);
                p.surface_active = Color32::from_rgb(0x28, 0x30, 0x44);
                p.surface_elevated = Color32::from_rgb(0x18, 0x1D, 0x2B);
                p.border = Color32::from_rgb(0x32, 0x3B, 0x50);
                p.hairline = Color32::from_rgb(0x23, 0x2A, 0x3B);
                p.ink = Color32::from_rgb(0xF8, 0xFA, 0xFC);
                p.ink_muted = Color32::from_rgb(0x94, 0xA3, 0xB8);
                p.accent = Color32::from_rgb(0x0A, 0x84, 0xFF);
                p.accent_soft = Color32::from_rgba_unmultiplied(0x0A, 0x84, 0xFF, 52);
                p.accent_on = Color32::WHITE;
                p.tab_active_bg = Color32::from_rgb(0x28, 0x30, 0x44);
                p.handle_col = Color32::from_rgb(0x94, 0xA3, 0xB8);
            } else {
                p.frame_bg = Color32::from_rgb(0xEB, 0xF0, 0xF8);
                p.canvas = Color32::from_rgb(0xF4, 0xF7, 0xFC);
                p.surface = Color32::from_rgb(0xF7, 0xFA, 0xFE);
                p.surface_hover = Color32::WHITE;
                p.surface_active = Color32::WHITE;
                p.surface_elevated = Color32::from_rgb(0xFA, 0xFB, 0xFD);
                p.border = Color32::from_rgb(0xD6, 0xDF, 0xEC);
                p.hairline = Color32::from_rgb(0xE2, 0xE9, 0xF3);
                p.ink = Color32::from_rgb(0x0F, 0x17, 0x2A);
                p.ink_muted = Color32::from_rgb(0x47, 0x55, 0x69);
                p.accent = Color32::from_rgb(0x0A, 0x84, 0xFF);
                p.accent_soft = Color32::from_rgba_unmultiplied(0x0A, 0x84, 0xFF, 34);
                p.accent_on = Color32::WHITE;
                p.tab_active_bg = Color32::WHITE;
                p.handle_col = Color32::from_rgb(0x64, 0x74, 0x8B);
            }
        }
        WindowSurfaceStyle::Glass => {
            if dark {
                p.frame_bg = Color32::from_rgb(0x16, 0x1A, 0x22);
                p.surface_elevated = Color32::from_rgb(0x20, 0x25, 0x30);
                p.surface = Color32::from_rgb(0x26, 0x2C, 0x38);
                p.border = Color32::from_rgb(0x36, 0x3E, 0x4E);
                p.hairline = Color32::from_rgb(0x2A, 0x31, 0x3E);
            } else {
                p.frame_bg = Color32::from_rgb(0xEB, 0xF0, 0xF7);
                p.surface_elevated = Color32::WHITE;
                p.surface = Color32::from_rgb(0xF7, 0xF9, 0xFC);
                p.surface_hover = Color32::from_rgb(0xEE, 0xF3, 0xFA);
                p.border = Color32::from_rgb(0xD5, 0xDD, 0xE9);
                p.hairline = Color32::from_rgb(0xE2, 0xE8, 0xF1);
            }
        }
        WindowSurfaceStyle::Transparent => {
            if dark {
                p.frame_bg = Color32::from_rgb(0x14, 0x19, 0x23);
                p.surface_elevated = Color32::from_rgb(0x1F, 0x26, 0x33);
                p.surface = Color32::from_rgb(0x25, 0x2D, 0x3C);
                p.border = Color32::from_rgb(0x3B, 0x46, 0x59);
                p.hairline = Color32::from_rgb(0x2C, 0x35, 0x45);
            } else {
                p.frame_bg = Color32::from_rgb(0xE4, 0xED, 0xF7);
                p.surface_elevated = Color32::from_rgb(0xF5, 0xF9, 0xFE);
                p.surface = Color32::from_rgb(0xED, 0xF3, 0xFA);
                p.border = Color32::from_rgb(0xCA, 0xD8, 0xE8);
                p.hairline = Color32::from_rgb(0xDA, 0xE4, 0xF0);
            }
        }
        WindowSurfaceStyle::Opaque => {}
    }
    if let Ok(mut guard) = cache.lock() {
        *guard = Some((
            Key {
                mode,
                accent,
                style,
                custom_hex: custom_hex.to_string(),
                sidebar_hex: sidebar_hex.to_string(),
                tab_hex: tab_hex.to_string(),
                handle_hex: handle_hex.to_string(),
            },
            p,
        ));
    }
    p
}

#[allow(dead_code)]
pub fn apply(ctx: &egui::Context, mode: ThemeMode, accent: AccentTheme) {
    apply_with_custom(ctx, mode, accent, "");
}

pub fn apply_with_custom(ctx: &egui::Context, mode: ThemeMode, accent: AccentTheme, custom_hex: &str) {
    ctx.set_visuals_of(egui::Theme::Dark, build_visuals_custom(ThemeMode::Ink, accent, custom_hex));
    ctx.set_visuals_of(egui::Theme::Light, build_visuals_custom(ThemeMode::Paper, accent, custom_hex));
    ctx.set_theme(match mode {
        ThemeMode::Ink => egui::ThemePreference::Dark,
        ThemeMode::Paper => egui::ThemePreference::Light,
    });
}

fn build_visuals_from_palette(mode: ThemeMode, p: Palette) -> Visuals {
    let mut visuals = match mode {
        ThemeMode::Ink => Visuals::dark(),
        ThemeMode::Paper => Visuals::light(),
    };
    visuals.dark_mode = matches!(mode, ThemeMode::Ink);
    visuals.panel_fill = p.frame_bg;
    visuals.window_fill = p.surface_elevated;
    visuals.extreme_bg_color = p.surface_active;
    visuals.faint_bg_color = p.surface;
    visuals.override_text_color = Some(p.ink);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.menu_corner_radius = CornerRadius::same(10);

    let radius = CornerRadius::same(9);

    visuals.widgets.noninteractive.bg_fill = p.frame_bg;
    visuals.widgets.noninteractive.weak_bg_fill = p.frame_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.hairline);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.ink_muted);

    visuals.widgets.inactive.bg_fill = p.surface;
    visuals.widgets.inactive.weak_bg_fill = p.surface;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.inactive.corner_radius = radius;

    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.accent.gamma_multiply(0.55));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.hovered.corner_radius = radius;

    visuals.widgets.active.bg_fill = p.surface_active;
    visuals.widgets.active.weak_bg_fill = p.surface_active;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.active.corner_radius = radius;

    visuals.widgets.open.bg_fill = p.surface_hover;
    visuals.widgets.open.weak_bg_fill = p.surface_hover;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.ink);
    visuals.widgets.open.corner_radius = radius;

    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);
    visuals
}

/// Applies calm floating rounded scrollbars matching Vane's `vane://` internal pages
/// without mutating widget fills or borders across Settings and popovers.
pub fn apply_unified_scroll_style(ctx: &egui::Context, _p: Palette) {
    ctx.style_mut(|st| {
        let mut sc = egui::style::ScrollStyle::floating();
        sc.bar_width = 5.0;
        sc.floating_width = 3.5;
        sc.handle_min_length = 28.0;
        sc.bar_outer_margin = 4.0;
        sc.bar_inner_margin = 4.0;
        sc.floating_allocated_width = 0.0;
        sc.foreground_color = true;
        sc.dormant_handle_opacity = 0.25;
        sc.active_handle_opacity = 0.58;
        sc.dormant_background_opacity = 0.0;
        sc.active_background_opacity = 0.06;
        st.spacing.scroll = sc;
    });
}

/// Applies calibrated `egui::Visuals` matching the active `WindowSurfaceStyle` and custom parts
/// across the main shell, Settings window, and every floating menu/popover.
#[allow(clippy::too_many_arguments)]
pub fn apply_with_style(
    ctx: &egui::Context,
    mode: ThemeMode,
    accent: AccentTheme,
    accent_hex: &str,
    sidebar_hex: &str,
    tab_hex: &str,
    handle_hex: &str,
    style: WindowSurfaceStyle,
) {
    let dark_p = palette_with_style(
        ThemeMode::Ink,
        accent,
        accent_hex,
        sidebar_hex,
        tab_hex,
        handle_hex,
        style,
    );
    let light_p = palette_with_style(
        ThemeMode::Paper,
        accent,
        accent_hex,
        sidebar_hex,
        tab_hex,
        handle_hex,
        style,
    );
    ctx.set_visuals_of(egui::Theme::Dark, build_visuals_from_palette(ThemeMode::Ink, dark_p));
    ctx.set_visuals_of(egui::Theme::Light, build_visuals_from_palette(ThemeMode::Paper, light_p));
    ctx.set_theme(match mode {
        ThemeMode::Ink => egui::ThemePreference::Dark,
        ThemeMode::Paper => egui::ThemePreference::Light,
    });
    let active_p = match mode {
        ThemeMode::Ink => dark_p,
        ThemeMode::Paper => light_p,
    };
    ctx.style_mut(|st| {
        let mut sc = egui::style::ScrollStyle::floating();
        sc.bar_width = 6.0;
        sc.floating_width = 3.5;
        sc.handle_min_length = 28.0;
        sc.bar_outer_margin = 3.0;
        sc.bar_inner_margin = 3.0;
        sc.floating_allocated_width = 0.0;
        sc.foreground_color = false;
        st.spacing.scroll = sc;
        let _ = active_p;
    });
}

fn blend_rgba(dst: &mut [f32; 4], rgb: [f32; 3], a: f32) {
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

/// Approved V. squircle mark (4x4 supersampled SDF) for window & taskbar icons.
pub fn build_vane_icon() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];

    let rim_white = [1.0_f32, 1.0, 1.0];
    let rim_line = [0xDE as f32 / 255.0, 0xE6 as f32 / 255.0, 0xF2 as f32 / 255.0];
    let ink = [0x11 as f32 / 255.0, 0x18 as f32 / 255.0, 0x27 as f32 / 255.0];
    let dot_blue = [0x0A as f32 / 255.0, 0x84 as f32 / 255.0, 0xFF as f32 / 255.0];

    let seg_dist = |px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32| -> f32 {
        let vx = bx - ax;
        let vy = by - ay;
        let len2 = vx * vx + vy * vy;
        let t = (((px - ax) * vx + (py - ay) * vy) / len2).clamp(0.0, 1.0);
        (px - (ax + t * vx)).hypot(py - (ay + t * vy))
    };

    let margin = 0.032_f32;
    let corner = 0.255_f32;
    let border_w = 0.055_f32;
    let rim_w = 0.020_f32;
    let v_rad = 0.056_f32;
    let d_rad = 0.068_f32;
    let samples = [0.125_f32, 0.375, 0.625, 0.875];
    for y in 0..size {
        for x in 0..size {
            let mut acc = [0.0_f32; 4];
            for sy in samples {
                for sx in samples {
                    let nx = (x as f32 + sx) / size as f32;
                    let ny = (y as f32 + sy) / size as f32;
                    let fx = (nx - 0.5).abs() - (0.5 - margin - corner);
                    let fy = (ny - 0.5).abs() - (0.5 - margin - corner);
                    let sq = fx.max(0.0).hypot(fy.max(0.0)) + fx.max(fy).min(0.0) - corner;
                    let mut col = [0.0_f32; 4];

                    if sq <= 0.0 {
                        let g = ((nx + ny) * 0.5).clamp(0.0, 1.0);
                        let inner_rgb = [
                            (0xFA as f32 * (1.0 - g) + 0xEB as f32 * g) / 255.0,
                            (0xFB as f32 * (1.0 - g) + 0xF3 as f32 * g) / 255.0,
                            (0xFD as f32 * (1.0 - g) + 0xFD as f32 * g) / 255.0,
                        ];
                        if sq > -border_w {
                            blend_rgba(&mut col, rim_white, 1.0);
                        } else {
                            blend_rgba(&mut col, inner_rgb, 1.0);
                        }
                        if sq > -rim_w {
                            blend_rgba(&mut col, rim_line, 0.82);
                        }
                        let dv = seg_dist(nx, ny, 0.275, 0.355, 0.435, 0.675)
                            .min(seg_dist(nx, ny, 0.435, 0.675, 0.595, 0.355));
                        if dv <= v_rad {
                            blend_rgba(&mut col, ink, 1.0);
                        }
                        if (nx - 0.695).hypot(ny - 0.640) <= d_rad {
                            blend_rgba(&mut col, dot_blue, 1.0);
                        }
                    }

                    for c in 0..4 {
                        acc[c] += col[c];
                    }
                }
            }
            let idx = (y * size + x) * 4;
            for c in 0..4 {
                rgba[idx + c] = ((acc[c] / 16.0).clamp(0.0, 1.0) * 255.0).round() as u8;
            }
        }
    }

    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_mode_auto_adapts_light_custom_sidebar_and_tab_colors() {
        let p = palette_with_custom_parts(
            ThemeMode::Ink,
            AccentTheme::Cloud,
            "#C96442",
            "#F9EFEA",
            "#FFFFFF",
            "#121418",
        );
        for (name, bg) in [
            ("frame_bg", p.frame_bg),
            ("surface", p.surface),
            ("surface_hover", p.surface_hover),
            ("surface_elevated", p.surface_elevated),
            ("tab_active_bg", p.tab_active_bg),
        ] {
            let lum = relative_luminance(bg);
            assert!(lum < 0.14, "{name} stayed too bright in dark mode: lum={lum:.3} ({bg:?})");
            let cr = contrast_ratio(p.ink, bg);
            assert!(cr >= 4.5, "{name} contrast against ink too low: {cr:.2} ({bg:?})");
        }
        assert!(
            relative_luminance(p.handle_col) >= 0.22,
            "dark custom handle color should lift for visibility on OLED chrome: {:?}",
            p.handle_col
        );
    }

    #[test]
    fn dark_mode_obsidian_graphite_hierarchy_is_layered_and_neutral() {
        for accent in AccentTheme::ALL {
            let p = palette(ThemeMode::Ink, accent);
            let lc = relative_luminance(p.canvas);
            let lf = relative_luminance(p.frame_bg);
            let le = relative_luminance(p.surface_elevated);
            let ls = relative_luminance(p.surface);
            assert!(lc < lf && lf < le && le < ls, "hierarchy out of order for {accent:?}");
            assert!(contrast_ratio(p.ink, p.surface_elevated) >= 10.0);
            assert!(contrast_ratio(p.ink_muted, p.surface_elevated) >= 4.5);
            assert!(contrast_ratio(p.ink_muted, p.frame_bg) >= 4.5);
        }
    }

    #[test]
    fn liquid_glass_uses_frosted_crystal_in_light_and_smoked_in_dark() {
        let p_light = palette_with_style(
            ThemeMode::Paper,
            AccentTheme::Cloud,
            "",
            "",
            "",
            "",
            WindowSurfaceStyle::LiquidGlass,
        );
        let p_dark = palette_with_style(
            ThemeMode::Ink,
            AccentTheme::Cloud,
            "",
            "",
            "",
            "",
            WindowSurfaceStyle::LiquidGlass,
        );
        assert!(!p_light.is_dark(), "Light LiquidGlass must use Frosted Crystal");
        assert!(p_dark.is_dark(), "Dark LiquidGlass must use Smoked Crystal");
        for (label, p) in [("light", p_light), ("dark", p_dark)] {
            assert!(
                contrast_ratio(p.ink, p.frame_bg) >= 10.0,
                "LiquidGlass ink/frame_bg contrast too low in {label}"
            );
            assert!(
                contrast_ratio(p.ink, p.surface_elevated) >= 9.0,
                "LiquidGlass ink/surface_elevated contrast too low in {label}"
            );
        }
    }

    #[test]
    fn liquid_glass_ignores_custom_browser_colors_for_pure_palette() {
        let p_light = palette_with_style(
            ThemeMode::Paper,
            AccentTheme::Blossom,
            "#C96442",
            "#F9EFEA",
            "#FF00FF",
            "#00FF00",
            WindowSurfaceStyle::LiquidGlass,
        );
        assert_eq!(p_light.accent, Color32::from_rgb(0x0A, 0x84, 0xFF));
        assert_eq!(p_light.accent_on, Color32::WHITE);
        assert_eq!(p_light.frame_bg, Color32::from_rgb(0xEB, 0xF0, 0xF8));
        assert_eq!(p_light.tab_active_bg, Color32::WHITE);
        assert_eq!(p_light.handle_col, Color32::from_rgb(0x64, 0x74, 0x8B));

        let p_dark = palette_with_style(
            ThemeMode::Ink,
            AccentTheme::Blossom,
            "#C96442",
            "#F9EFEA",
            "#FF00FF",
            "#00FF00",
            WindowSurfaceStyle::LiquidGlass,
        );
        assert_eq!(p_dark.accent, Color32::from_rgb(0x0A, 0x84, 0xFF));
        assert_eq!(p_dark.accent_on, Color32::WHITE);
        assert_eq!(p_dark.frame_bg, Color32::from_rgb(0x12, 0x16, 0x22));
        assert_eq!(p_dark.tab_active_bg, Color32::from_rgb(0x28, 0x30, 0x44));
        assert_eq!(p_dark.handle_col, Color32::from_rgb(0x94, 0xA3, 0xB8));
    }

    #[test]
    fn fresnel_rim_mesh_has_valid_closed_perimeter() {
        let rect = Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(140.0, 36.0));
        let mesh = build_liquid_glass_fresnel_rim_mesh(rect, 12.0, true, 0.5, true);
        assert!(mesh.vertices.len() >= 72);
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(mesh.vertices.iter().all(|v| v.pos.x.is_finite() && v.pos.y.is_finite()));
    }

    #[test]
    fn light_liquid_glass_visuals_use_dark_readable_text() {
        let light_lg = palette_with_style(
            ThemeMode::Paper,
            AccentTheme::Cloud,
            "",
            "",
            "",
            "",
            WindowSurfaceStyle::LiquidGlass,
        );
        let vis = build_visuals_from_palette(ThemeMode::Paper, light_lg);
        assert!(!vis.dark_mode);
        assert_eq!(vis.override_text_color, Some(Color32::from_rgb(0x0F, 0x17, 0x2A)));
        assert!(contrast_ratio(Color32::from_rgb(0x0F, 0x17, 0x2A), light_lg.surface_elevated) >= 12.0);
    }
}
