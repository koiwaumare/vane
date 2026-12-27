use eframe::egui::{self, Color32, CornerRadius, Rect, Stroke, Visuals};
use material_colors::color::Argb;
use material_colors::theme::ThemeBuilder;
use vane_core::{AccentTheme, TabGroupColor, ThemeMode, WindowSurfaceStyle};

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
    match (mode, accent) {
        // Light mode Arc-inspired tinted frames with hue-tinted ink_muted (>= 4.5:1 contrast)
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
        },
        // Dark mode Arc-inspired deep tinted frames
        (ThemeMode::Ink, AccentTheme::Cloud) => Palette {
            frame_bg: Color32::from_rgb(0x12, 0x1A, 0x28),
            canvas: Color32::from_rgb(0x0E, 0x11, 0x18),
            surface: Color32::from_rgb(0x1A, 0x25, 0x38),
            surface_hover: Color32::from_rgb(0x23, 0x30, 0x47),
            surface_active: Color32::from_rgb(0x2A, 0x3B, 0x58),
            surface_elevated: Color32::from_rgb(0x18, 0x22, 0x33),
            border: Color32::from_rgb(0x2A, 0x3A, 0x54),
            hairline: Color32::from_rgb(0x22, 0x30, 0x47),
            ink: Color32::from_rgb(0xEE, 0xF3, 0xFC),
            ink_muted: Color32::from_rgb(0x98, 0xAB, 0xC9),
            accent: Color32::from_rgb(0x66, 0x99, 0xFF),
            accent_soft: Color32::from_rgba_unmultiplied(0x66, 0x99, 0xFF, 44),
            accent_on: Color32::from_rgb(0x0D, 0x15, 0x24),
            tab_active_bg: Color32::from_rgb(0x2A, 0x3B, 0x58),
            handle_col: Color32::from_rgb(0x98, 0xAB, 0xC9),
            shield_green: Color32::from_rgb(0x3D, 0xCF, 0x91),
            warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
            error: Color32::from_rgb(0xF4, 0x6A, 0x72),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
        },
        (ThemeMode::Ink, AccentTheme::Blossom) => Palette {
            frame_bg: Color32::from_rgb(0x24, 0x14, 0x1B),
            canvas: Color32::from_rgb(0x10, 0x0E, 0x12),
            surface: Color32::from_rgb(0x32, 0x1C, 0x26),
            surface_hover: Color32::from_rgb(0x3F, 0x24, 0x30),
            surface_active: Color32::from_rgb(0x4D, 0x2B, 0x3B),
            surface_elevated: Color32::from_rgb(0x2B, 0x19, 0x21),
            border: Color32::from_rgb(0x4C, 0x2C, 0x3A),
            hairline: Color32::from_rgb(0x3C, 0x22, 0x2E),
            ink: Color32::from_rgb(0xFB, 0xEE, 0xF3),
            ink_muted: Color32::from_rgb(0xC9, 0x9A, 0xAD),
            accent: Color32::from_rgb(0xF2, 0x79, 0x9F),
            accent_soft: Color32::from_rgba_unmultiplied(0xF2, 0x79, 0x9F, 44),
            accent_on: Color32::from_rgb(0x26, 0x0E, 0x17),
            tab_active_bg: Color32::from_rgb(0x4D, 0x2B, 0x3B),
            handle_col: Color32::from_rgb(0xC9, 0x9A, 0xAD),
            shield_green: Color32::from_rgb(0x3D, 0xCF, 0x91),
            warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
            error: Color32::from_rgb(0xF4, 0x6A, 0x72),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
        },
        (ThemeMode::Ink, AccentTheme::Sage) => Palette {
            frame_bg: Color32::from_rgb(0x11, 0x1F, 0x1A),
            canvas: Color32::from_rgb(0x0D, 0x11, 0x10),
            surface: Color32::from_rgb(0x19, 0x2D, 0x26),
            surface_hover: Color32::from_rgb(0x21, 0x3B, 0x31),
            surface_active: Color32::from_rgb(0x29, 0x47, 0x3B),
            surface_elevated: Color32::from_rgb(0x16, 0x26, 0x20),
            border: Color32::from_rgb(0x28, 0x46, 0x3B),
            hairline: Color32::from_rgb(0x1F, 0x38, 0x2F),
            ink: Color32::from_rgb(0xEB, 0xF7, 0xF2),
            ink_muted: Color32::from_rgb(0x94, 0xBF, 0xAE),
            accent: Color32::from_rgb(0x47, 0xC4, 0x96),
            accent_soft: Color32::from_rgba_unmultiplied(0x47, 0xC4, 0x96, 44),
            accent_on: Color32::from_rgb(0x0A, 0x1F, 0x17),
            tab_active_bg: Color32::from_rgb(0x29, 0x47, 0x3B),
            handle_col: Color32::from_rgb(0x94, 0xBF, 0xAE),
            shield_green: Color32::from_rgb(0x47, 0xC4, 0x96),
            warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
            error: Color32::from_rgb(0xF4, 0x6A, 0x72),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
        },
        (ThemeMode::Ink, AccentTheme::Lavender) => Palette {
            frame_bg: Color32::from_rgb(0x1A, 0x16, 0x29),
            canvas: Color32::from_rgb(0x0F, 0x0E, 0x14),
            surface: Color32::from_rgb(0x25, 0x20, 0x3B),
            surface_hover: Color32::from_rgb(0x30, 0x29, 0x4B),
            surface_active: Color32::from_rgb(0x3A, 0x32, 0x5B),
            surface_elevated: Color32::from_rgb(0x20, 0x1C, 0x32),
            border: Color32::from_rgb(0x3C, 0x33, 0x5E),
            hairline: Color32::from_rgb(0x2F, 0x28, 0x4A),
            ink: Color32::from_rgb(0xF2, 0xEF, 0xFC),
            ink_muted: Color32::from_rgb(0xAB, 0xA0, 0xCC),
            accent: Color32::from_rgb(0x9A, 0x86, 0xF2),
            accent_soft: Color32::from_rgba_unmultiplied(0x9A, 0x86, 0xF2, 44),
            accent_on: Color32::from_rgb(0x16, 0x10, 0x2C),
            tab_active_bg: Color32::from_rgb(0x3A, 0x32, 0x5B),
            handle_col: Color32::from_rgb(0xAB, 0xA0, 0xCC),
            shield_green: Color32::from_rgb(0x3D, 0xCF, 0x91),
            warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
            error: Color32::from_rgb(0xF4, 0x6A, 0x72),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
        },
        (ThemeMode::Ink, AccentTheme::Paper) => Palette {
            frame_bg: Color32::from_rgb(0x17, 0x19, 0x1F),
            canvas: Color32::from_rgb(0x0F, 0x11, 0x15),
            surface: Color32::from_rgb(0x22, 0x25, 0x2E),
            surface_hover: Color32::from_rgb(0x2C, 0x30, 0x3B),
            surface_active: Color32::from_rgb(0x36, 0x3B, 0x48),
            surface_elevated: Color32::from_rgb(0x1E, 0x21, 0x29),
            border: Color32::from_rgb(0x36, 0x3B, 0x47),
            hairline: Color32::from_rgb(0x2A, 0x2E, 0x38),
            ink: Color32::from_rgb(0xF2, 0xF4, 0xF8),
            ink_muted: Color32::from_rgb(0xA1, 0xA8, 0xB6),
            accent: Color32::from_rgb(0xD5, 0xDB, 0xE6),
            accent_soft: Color32::from_rgba_unmultiplied(0xD5, 0xDB, 0xE6, 36),
            accent_on: Color32::from_rgb(0x14, 0x17, 0x1D),
            tab_active_bg: Color32::from_rgb(0x36, 0x3B, 0x48),
            handle_col: Color32::from_rgb(0xA1, 0xA8, 0xB6),
            shield_green: Color32::from_rgb(0x3D, 0xCF, 0x91),
            warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
            error: Color32::from_rgb(0xF4, 0x6A, 0x72),
            close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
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
            }
        }
        ThemeMode::Ink => {
            let accent_ui = if lum < 0.28 {
                lerp_color(custom, Color32::WHITE, 0.45)
            } else {
                custom
            };
            let on_ink = if (0.2126 * (accent_ui.r() as f32 / 255.0)
                + 0.7152 * (accent_ui.g() as f32 / 255.0)
                + 0.0722 * (accent_ui.b() as f32 / 255.0))
                > 0.56
            {
                Color32::from_rgb(0x0E, 0x12, 0x1A)
            } else {
                Color32::WHITE
            };
            Palette {
                frame_bg: lerp_color(Color32::from_rgb(0x14, 0x16, 0x1C), custom, 0.14),
                canvas: Color32::from_rgb(0x0E, 0x10, 0x14),
                surface: lerp_color(Color32::from_rgb(0x1C, 0x20, 0x28), custom, 0.18),
                surface_hover: lerp_color(Color32::from_rgb(0x25, 0x2A, 0x35), custom, 0.23),
                surface_active: lerp_color(Color32::from_rgb(0x2E, 0x34, 0x42), custom, 0.26),
                surface_elevated: lerp_color(Color32::from_rgb(0x19, 0x1D, 0x25), custom, 0.15),
                border: lerp_color(Color32::from_rgb(0x32, 0x38, 0x46), custom, 0.26),
                hairline: lerp_color(Color32::from_rgb(0x26, 0x2B, 0x36), custom, 0.20),
                ink: Color32::from_rgb(0xF1, 0xF3, 0xF8),
                ink_muted: lerp_color(Color32::from_rgb(0x9E, 0xA6, 0xB8), custom, 0.18),
                accent: accent_ui,
                accent_soft: Color32::from_rgba_unmultiplied(accent_ui.r(), accent_ui.g(), accent_ui.b(), 46),
                accent_on: on_ink,
                tab_active_bg: lerp_color(Color32::from_rgb(0x2E, 0x34, 0x42), custom, 0.26),
                handle_col: lerp_color(Color32::from_rgb(0x9E, 0xA6, 0xB8), custom, 0.18),
                shield_green: Color32::from_rgb(0x3D, 0xCF, 0x91),
                warning: Color32::from_rgb(0xF5, 0xB3, 0x42),
                error: Color32::from_rgb(0xF4, 0x6A, 0x72),
                close_hover: Color32::from_rgb(0xD9, 0x38, 0x2E),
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
    if let Some([r, g, b]) = parse_hex_rgb(sidebar_hex) {
        let sb = Color32::from_rgb(r, g, b);
        p.frame_bg = sb;
        let is_dark = matches!(mode, ThemeMode::Ink);
        p.surface = if is_dark {
            lerp_color(sb, Color32::WHITE, 0.08)
        } else {
            lerp_color(sb, Color32::from_rgb(0x14, 0x1A, 0x28), 0.06)
        };
        p.surface_hover = if is_dark {
            lerp_color(sb, Color32::WHITE, 0.14)
        } else {
            lerp_color(sb, Color32::from_rgb(0x14, 0x1A, 0x28), 0.10)
        };
        p.border = if is_dark {
            lerp_color(sb, Color32::WHITE, 0.20)
        } else {
            lerp_color(sb, Color32::from_rgb(0x14, 0x1A, 0x28), 0.16)
        };
        p.hairline = if is_dark {
            lerp_color(sb, Color32::WHITE, 0.14)
        } else {
            lerp_color(sb, Color32::from_rgb(0x14, 0x1A, 0x28), 0.11)
        };
    }
    if let Some([r, g, b]) = parse_hex_rgb(tab_hex) {
        p.tab_active_bg = Color32::from_rgb(r, g, b);
        p.surface_active = p.tab_active_bg;
    } else {
        p.tab_active_bg = p.surface_active;
    }
    if let Some([r, g, b]) = parse_hex_rgb(handle_hex) {
        p.handle_col = Color32::from_rgb(r, g, b);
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
            if dark {
                p.border = Color32::from_rgb(0x4A, 0x58, 0x70);
                p.hairline = Color32::from_rgb(0x3E, 0x4B, 0x62);
                p.surface_elevated = Color32::from_rgb(0x22, 0x29, 0x36);
            } else {
                p.frame_bg = Color32::from_rgb(0xEE, 0xF3, 0xFB);
                p.border = Color32::from_rgb(0xC8, 0xD8, 0xF0);
                p.hairline = Color32::from_rgb(0xD8, 0xE3, 0xF5);
                p.surface_elevated = Color32::from_rgb(0xFC, 0xFD, 0xFF);
            }
        }
        WindowSurfaceStyle::Glass => {
            if !dark {
                p.frame_bg = Color32::from_rgb(0xF1, 0xF4, 0xF9);
                p.border = Color32::from_rgb(0xD6, 0xDD, 0xE8);
                p.hairline = Color32::from_rgb(0xE1, 0xE6, 0xF0);
            }
        }
        WindowSurfaceStyle::Opaque | WindowSurfaceStyle::Transparent => {}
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

/// Applies calm floating rounded scrollbars matching Vane's `vane://` internal pages.
pub fn apply_unified_scroll_style(ctx: &egui::Context, p: Palette) {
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

        // Subtle pill scrollbar thumb colors aligned to active palette (no stark dark solid bars)
        st.visuals.widgets.inactive.bg_fill = p.border.gamma_multiply(0.75);
        st.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
        st.visuals.widgets.hovered.bg_fill = p.ink_muted.gamma_multiply(0.55);
        st.visuals.widgets.hovered.bg_stroke = Stroke::NONE;
        st.visuals.widgets.active.bg_fill = p.accent.gamma_multiply(0.80);
        st.visuals.widgets.active.bg_stroke = Stroke::NONE;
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

fn point_in_quad(px: f32, py: f32, q: [(f32, f32); 4]) -> bool {
    let mut pos = false;
    let mut neg = false;
    for i in 0..4 {
        let (x1, y1) = q[i];
        let (x2, y2) = q[(i + 1) % 4];
        let c = (x2 - x1) * (py - y1) - (y2 - y1) * (px - x1);
        if c > 0.0 {
            pos = true;
        } else if c < 0.0 {
            neg = true;
        }
    }
    !(pos && neg)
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

/// Approved Concept B — Compass Cut inside a Pure Porcelain rounded squircle (4x4 supersampled).
pub fn build_vane_icon() -> egui::IconData {
    let size = 64usize;
    let mut rgba = vec![0u8; size * size * 4];

    let bg_white = [1.0_f32, 1.0, 1.0];
    let rim_col = [0xCB as f32 / 255.0, 0xD5 as f32 / 255.0, 0xE1 as f32 / 255.0];
    let slate = [0x15 as f32 / 255.0, 0x1D as f32 / 255.0, 0x33 as f32 / 255.0];
    let cobalt = [0x25 as f32 / 255.0, 0x63 as f32 / 255.0, 0xEB as f32 / 255.0];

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

    let margin = 0.039_f32;
    let corner = 0.215_f32;
    let rim_w = 1.6_f32 / size as f32;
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
                        blend_rgba(&mut col, bg_white, 1.0);
                        if sq > -rim_w {
                            blend_rgba(&mut col, rim_col, 0.92);
                        }
                        if point_in_quad(nx, ny, quad_left) || point_in_quad(nx, ny, quad_stub) {
                            blend_rgba(&mut col, slate, 1.0);
                        }
                        if point_in_quad(nx, ny, quad_fin) {
                            blend_rgba(&mut col, cobalt, 1.0);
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
