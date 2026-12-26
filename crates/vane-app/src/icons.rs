use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, Vec2};
use std::f32::consts::PI;

use crate::motion;
use crate::theme::{lerp_color, Palette};

#[derive(Debug, Clone, Copy)]
pub enum NavIcon {
    Sidebar,
    Back,
    Forward,
    Reload,
}

#[derive(Debug, Clone, Copy)]
pub enum DockIcon {
    Split,
    Ai,
    Downloads,
    Plugins,
    MoreDots,
    Gear,
}

#[derive(Debug, Clone, Copy)]
pub enum WinBtn {
    Minimize,
    Maximize { is_maximized: bool },
    Close,
}

#[derive(Debug, Clone, Copy)]
pub enum SettingsIcon {
    General,
    Appearance,
    Vault,
    Privacy,
    Media,
    Pdf,
    Downloads,
    Tabs,
    Extensions,
    About,
}

/// Precision geometric folded-ribbon Vane Aerofoil Monogram.
pub fn draw_vane_logo(ui: &mut egui::Ui, size: f32, p: Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let lift = motion::spring_back_t(ui.ctx(), resp.id.with("vane_lift"), resp.hovered());
    let lift_c = rect.center() + egui::vec2(0.0, -lift * 1.2);
    paint_vane_logo(ui.painter(), lift_c, size, p);
    resp
}

pub fn paint_vane_logo(painter: &egui::Painter, c: Pos2, size: f32, _p: Palette) {
    let pt = |nx: f32, ny: f32| Pos2::new(c.x + (nx - 0.5) * size, c.y + (ny - 0.5) * size);
    let bg = Rect::from_center_size(c, Vec2::splat(size));
    let corner = (size * 0.22).max(3.5);
    painter.rect_filled(bg, corner, Color32::WHITE);
    painter.rect_stroke(
        bg,
        corner,
        Stroke::new((size * 0.035).max(0.8), Color32::from_rgb(0xCB, 0xD5, 0xE1)),
        egui::StrokeKind::Inside,
    );

    let slate = Color32::from_rgb(0x15, 0x1D, 0x33);
    let cobalt = Color32::from_rgb(0x25, 0x63, 0xEB);

    let left_arm = vec![
        pt(52.00 / 256.0, 62.00 / 256.0),
        pt(91.65 / 256.0, 62.00 / 256.0),
        pt(147.83 / 256.0, 159.29 / 256.0),
        pt(128.00 / 256.0, 193.64 / 256.0),
    ];
    let right_stub = vec![
        pt(128.00 / 256.0, 124.96 / 256.0),
        pt(137.91 / 256.0, 107.79 / 256.0),
        pt(167.65 / 256.0, 124.96 / 256.0),
        pt(147.83 / 256.0, 159.29 / 256.0),
    ];
    let compass_fin = vec![
        pt(164.35 / 256.0, 62.00 / 256.0),
        pt(204.00 / 256.0, 62.00 / 256.0),
        pt(175.91 / 256.0, 110.65 / 256.0),
        pt(146.17 / 256.0, 93.48 / 256.0),
    ];

    painter.add(Shape::convex_polygon(left_arm, slate, Stroke::NONE));
    painter.add(Shape::convex_polygon(right_stub, slate, Stroke::NONE));
    painter.add(Shape::convex_polygon(compass_fin, cobalt, Stroke::NONE));
}

/// Arc-style logo-only site emblem for pinned favorites tiles and the new tab page.
#[allow(dead_code)]
pub fn draw_site_emblem(
    painter: &egui::Painter,
    c: Pos2,
    radius: f32,
    title: &str,
    url: &str,
    p: Palette,
) {
    let lower_u = url.to_ascii_lowercase();
    let lower_t = title.to_ascii_lowercase();

    if lower_u.contains("google.") {
        // Clean colorful G ring emblem
        let r = radius * 0.72;
        let segs = [
            (-0.4_f32, 0.9_f32, Color32::from_rgb(0x42, 0x85, 0xF4)),
            (0.9, 2.3, Color32::from_rgb(0x34, 0xA8, 0x53)),
            (2.3, 3.6, Color32::from_rgb(0xFB, 0xBC, 0x05)),
            (3.6, 5.2, Color32::from_rgb(0xEA, 0x43, 0x35)),
        ];
        for (a0, a1, col) in segs {
            let pts: Vec<Pos2> = (0..=8)
                .map(|i| {
                    let a = a0 + (a1 - a0) * (i as f32 / 8.0);
                    Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r)
                })
                .collect();
            painter.add(Shape::line(pts, Stroke::new(2.3_f32, col)));
        }
        painter.line_segment(
            [Pos2::new(c.x, c.y), Pos2::new(c.x + r, c.y)],
            Stroke::new(2.2_f32, Color32::from_rgb(0x42, 0x85, 0xF4)),
        );
        return;
    }

    if lower_u.contains("github.") {
        let fg = p.ink;
        painter.circle_filled(c, radius * 0.82, fg);
        // Cute simple ear silhouettes + inner face
        painter.circle_filled(Pos2::new(c.x - 4.0, c.y - 4.8), 2.1, fg);
        painter.circle_filled(Pos2::new(c.x + 4.0, c.y - 4.8), 2.1, fg);
        painter.circle_filled(Pos2::new(c.x, c.y + 0.6), radius * 0.44, p.surface_active);
        painter.circle_filled(Pos2::new(c.x - 1.8, c.y + 0.2), 1.0, fg);
        painter.circle_filled(Pos2::new(c.x + 1.8, c.y + 0.2), 1.0, fg);
        return;
    }

    if lower_u.contains("youtube.") {
        let rect = Rect::from_center_size(c, egui::vec2(radius * 1.9, radius * 1.35));
        painter.rect_filled(rect, 4.0, Color32::from_rgb(0xE6, 0x2B, 0x2B));
        let play = vec![
            Pos2::new(c.x - 2.0, c.y - 3.0),
            Pos2::new(c.x + 3.4, c.y),
            Pos2::new(c.x - 2.0, c.y + 3.0),
        ];
        painter.add(Shape::convex_polygon(play, Color32::WHITE, Stroke::NONE));
        return;
    }

    if lower_u.contains("rust-lang.") {
        let rust_col = Color32::from_rgb(0xC9, 0x51, 0x2E);
        painter.circle_stroke(c, radius * 0.68, Stroke::new(2.0_f32, rust_col));
        for k in 0..8 {
            let a = k as f32 * PI * 0.25;
            let p0 = Pos2::new(c.x + a.cos() * (radius * 0.62), c.y + a.sin() * (radius * 0.62));
            let p1 = Pos2::new(c.x + a.cos() * (radius * 0.90), c.y + a.sin() * (radius * 0.90));
            painter.line_segment([p0, p1], Stroke::new(2.0_f32, rust_col));
        }
        painter.text(
            c,
            egui::Align2::CENTER_CENTER,
            "R",
            egui::FontId::proportional(radius * 1.05),
            rust_col,
        );
        return;
    }

    if lower_u.contains("reddit.") {
        let col = Color32::from_rgb(0xFF, 0x45, 0x00);
        painter.circle_filled(c, radius * 0.85, col);
        painter.circle_filled(Pos2::new(c.x, c.y + 0.8), radius * 0.48, Color32::WHITE);
        painter.circle_filled(Pos2::new(c.x - 2.1, c.y + 0.3), 1.0, col);
        painter.circle_filled(Pos2::new(c.x + 2.1, c.y + 0.3), 1.0, col);
        return;
    }

    if lower_u.contains("wikipedia.") {
        painter.text(
            c,
            egui::Align2::CENTER_CENTER,
            "W",
            egui::FontId::proportional(radius * 1.55),
            p.ink,
        );
        return;
    }

    if lower_u.contains("x.com") || lower_u.contains("twitter.") {
        let d = radius * 0.58;
        let st = Stroke::new(2.0_f32, p.ink);
        painter.line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], st);
        painter.line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], st);
        return;
    }

    if lower_u.contains("vane://extensions") || lower_t == "extensions" {
        let d = 5.2_f32;
        let gap = 1.6_f32;
        let st = Stroke::new(1.5_f32, p.accent);
        for (ox, oy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let sq = Rect::from_center_size(
                Pos2::new(c.x + ox * (d * 0.5 + gap * 0.5), c.y + oy * (d * 0.5 + gap * 0.5)),
                Vec2::splat(d),
            );
            painter.rect_stroke(sq, 1.4, st, egui::StrokeKind::Middle);
        }
        return;
    }

    if lower_u.contains("vane://settings") {
        let st = Stroke::new(1.5_f32, p.accent);
        painter.circle_stroke(c, 3.0, st);
        for k in 0..8 {
            let a = k as f32 * PI * 0.25;
            painter.line_segment(
                [
                    Pos2::new(c.x + a.cos() * 4.8, c.y + a.sin() * 4.8),
                    Pos2::new(c.x + a.cos() * 6.8, c.y + a.sin() * 6.8),
                ],
                Stroke::new(1.8_f32, p.accent),
            );
        }
        painter.circle_stroke(c, 4.8, st);
        return;
    }

    if lower_u.contains("vane://history") {
        draw_clock_icon(painter, c, radius * 0.72, p.accent);
        return;
    }

    if lower_u.contains("example.com") {
        let col = Color32::from_rgb(0x1D, 0x8A, 0x62);
        let st = Stroke::new(1.4_f32, col);
        painter.circle_stroke(c, radius * 0.74, st);
        painter.line_segment(
            [Pos2::new(c.x - radius * 0.74, c.y), Pos2::new(c.x + radius * 0.74, c.y)],
            st,
        );
        painter.rect_stroke(
            Rect::from_center_size(c, egui::vec2(radius * 0.68, radius * 1.44)),
            radius * 0.34,
            st,
            egui::StrokeKind::Middle,
        );
        return;
    }

    // Fallback: clean rounded monogram tile tinted by domain hash
    let hash: usize = url
        .bytes()
        .chain(title.bytes())
        .fold(0usize, |acc, b| acc.wrapping_add(b as usize));
    let tint = match hash % 5 {
        0 => Color32::from_rgb(0x3B, 0x6C, 0xF5),
        1 => Color32::from_rgb(0x1F, 0x8A, 0x62),
        2 => Color32::from_rgb(0xC9, 0x51, 0x2E),
        3 => Color32::from_rgb(0x6D, 0x56, 0xD6),
        _ => Color32::from_rgb(0xC9, 0x4E, 0x7A),
    };
    let badge = Rect::from_center_size(c, Vec2::splat(radius * 1.9));
    painter.rect_filled(badge, 6.0, tint.gamma_multiply(0.18));
    let ch = title
        .chars()
        .find(|c| c.is_alphanumeric())
        .unwrap_or('V')
        .to_ascii_uppercase()
        .to_string();
    painter.text(
        c,
        egui::Align2::CENTER_CENTER,
        ch,
        egui::FontId::proportional(radius * 1.18),
        tint,
    );
}

pub fn draw_nav_icon_btn(
    ui: &mut egui::Ui,
    icon: NavIcon,
    enabled: bool,
    active: bool,
    p: Palette,
    tooltip: Option<&str>,
) -> egui::Response {
    let size = Vec2::splat(25.0);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(size, sense);
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };
    let resp = if let Some(tip) = tooltip {
        resp.on_hover_text(tip)
    } else {
        resp
    };

    let ht = motion::snappy_hover_t(
        ui.ctx(),
        resp.id.with("nav_hov"),
        enabled && (resp.hovered() || active),
    );
    if ht > 0.01 {
        let target = if resp.is_pointer_button_down_on() {
            p.surface_active
        } else {
            p.surface_hover
        };
        ui.painter()
            .rect_filled(rect, 7.0, lerp_color(Color32::TRANSPARENT, target, ht));
    }

    let color = if !enabled {
        p.ink_muted.gamma_multiply(0.38)
    } else if active {
        p.accent
    } else {
        lerp_color(p.ink_muted, p.ink, ht)
    };
    let stroke = Stroke::new(1.45_f32, color);
    let c = rect.center();

    match icon {
        NavIcon::Sidebar => {
            let box_rect = Rect::from_center_size(c, egui::vec2(13.5, 11.0));
            ui.painter()
                .rect_stroke(box_rect, 2.5, stroke, egui::StrokeKind::Middle);
            let div_x = box_rect.min.x + 4.5;
            ui.painter().line_segment(
                [Pos2::new(div_x, box_rect.min.y), Pos2::new(div_x, box_rect.max.y)],
                stroke,
            );
        }
        NavIcon::Back => {
            ui.painter().line_segment(
                [Pos2::new(c.x + 2.2, c.y - 4.2), Pos2::new(c.x - 2.2, c.y)],
                stroke,
            );
            ui.painter().line_segment(
                [Pos2::new(c.x - 2.2, c.y), Pos2::new(c.x + 2.2, c.y + 4.2)],
                stroke,
            );
        }
        NavIcon::Forward => {
            ui.painter().line_segment(
                [Pos2::new(c.x - 2.2, c.y - 4.2), Pos2::new(c.x + 2.2, c.y)],
                stroke,
            );
            ui.painter().line_segment(
                [Pos2::new(c.x + 2.2, c.y), Pos2::new(c.x - 2.2, c.y + 4.2)],
                stroke,
            );
        }
        NavIcon::Reload => {
            let r = 4.6_f32;
            let start = -0.35_f32 * PI;
            let sweep = 1.62_f32 * PI;
            let pts: Vec<Pos2> = (0..=18)
                .map(|i| {
                    let a = start + sweep * (i as f32 / 18.0);
                    Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r)
                })
                .collect();
            ui.painter().add(Shape::line(pts, stroke));
            let tip = Pos2::new(c.x + start.cos() * r, c.y + start.sin() * r);
            ui.painter()
                .line_segment([tip, Pos2::new(tip.x - 3.2, tip.y - 0.6)], stroke);
            ui.painter()
                .line_segment([tip, Pos2::new(tip.x - 0.5, tip.y + 3.2)], stroke);
        }
    }

    resp
}

pub fn draw_dock_icon_btn(
    ui: &mut egui::Ui,
    icon: DockIcon,
    active: bool,
    p: Palette,
    tooltip: Option<&str>,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(25.0, 26.0), egui::Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let resp = if let Some(tip) = tooltip {
        resp.on_hover_text(tip)
    } else {
        resp
    };

    let ht = motion::snappy_hover_t(ui.ctx(), resp.id.with("dock_t"), resp.hovered() || active);
    if ht > 0.01 {
        let base_fill = if active { p.surface_active } else { p.surface_hover };
        ui.painter()
            .rect_filled(rect, 8.0, lerp_color(Color32::TRANSPARENT, base_fill, ht));
        if active {
            ui.painter().rect_stroke(
                rect,
                8.0,
                Stroke::new(1.0_f32, p.border),
                egui::StrokeKind::Inside,
            );
        }
    }

    let color = if active {
        p.accent
    } else {
        lerp_color(p.ink_muted, p.ink, ht)
    };
    let stroke = Stroke::new(1.4_f32, color);
    let c = rect.center();

    match icon {
        DockIcon::Split => {
            let r = Rect::from_center_size(c, egui::vec2(14.0, 11.5));
            ui.painter()
                .rect_stroke(r, 2.5, stroke, egui::StrokeKind::Middle);
            ui.painter().line_segment(
                [Pos2::new(c.x, r.min.y), Pos2::new(c.x, r.max.y)],
                stroke,
            );
        }
        DockIcon::Ai => {
            draw_sparkle_icon(ui.painter(), c, 5.8, color);
        }
        DockIcon::Downloads => {
            draw_download_icon(ui.painter(), c, color);
        }
        DockIcon::Plugins => {
            let d = 5.0_f32;
            let gap = 1.6_f32;
            for (ox, oy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let sq = Rect::from_center_size(
                    Pos2::new(c.x + ox * (d * 0.5 + gap * 0.5), c.y + oy * (d * 0.5 + gap * 0.5)),
                    Vec2::splat(d),
                );
                ui.painter()
                    .rect_stroke(sq, 1.2, stroke, egui::StrokeKind::Middle);
            }
        }
        DockIcon::MoreDots => {
            for ox in [-4.5_f32, 0.0, 4.5] {
                ui.painter().circle_filled(Pos2::new(c.x + ox, c.y), 1.45, color);
            }
        }
        DockIcon::Gear => {
            ui.painter().circle_stroke(c, 2.6, stroke);
            let outer_r = 6.2_f32;
            let inner_r = 4.6_f32;
            for k in 0..8 {
                let a = k as f32 * PI * 0.25;
                let p0 = Pos2::new(c.x + a.cos() * inner_r, c.y + a.sin() * inner_r);
                let p1 = Pos2::new(c.x + a.cos() * outer_r, c.y + a.sin() * outer_r);
                ui.painter().line_segment([p0, p1], Stroke::new(1.85_f32, color));
            }
            ui.painter().circle_stroke(c, 4.5, stroke);
        }
    }

    resp
}

pub fn draw_shield_icon(painter: &egui::Painter, c: Pos2, enabled: bool, p: Palette) {
    let color = if enabled {
        p.shield_green
    } else {
        p.ink_muted.gamma_multiply(0.65)
    };
    let pts = vec![
        Pos2::new(c.x, c.y - 6.0),
        Pos2::new(c.x + 5.0, c.y - 4.0),
        Pos2::new(c.x + 4.4, c.y + 1.2),
        Pos2::new(c.x, c.y + 6.0),
        Pos2::new(c.x - 4.4, c.y + 1.2),
        Pos2::new(c.x - 5.0, c.y - 4.0),
    ];
    if enabled {
        painter.add(Shape::convex_polygon(
            pts.clone(),
            color.gamma_multiply(0.18),
            Stroke::new(1.3_f32, color),
        ));
        painter.line_segment(
            [Pos2::new(c.x - 2.0, c.y + 0.2), Pos2::new(c.x - 0.4, c.y + 2.0)],
            Stroke::new(1.3_f32, color),
        );
        painter.line_segment(
            [Pos2::new(c.x - 0.4, c.y + 2.0), Pos2::new(c.x + 2.4, c.y - 1.5)],
            Stroke::new(1.3_f32, color),
        );
    } else {
        let mut closed = pts;
        closed.push(closed[0]);
        painter.add(Shape::line(closed, Stroke::new(1.3_f32, color)));
    }
}

pub fn draw_clock_icon(painter: &egui::Painter, c: Pos2, radius: f32, color: Color32) {
    let st = Stroke::new(1.3_f32, color);
    painter.circle_stroke(c, radius, st);
    painter.line_segment([c, Pos2::new(c.x, c.y - radius * 0.52)], st);
    painter.line_segment([c, Pos2::new(c.x + radius * 0.42, c.y + radius * 0.22)], st);
}

pub fn draw_search_icon(painter: &egui::Painter, c: Pos2, radius: f32, color: Color32) {
    let st = Stroke::new(1.3_f32, color);
    let ring_c = Pos2::new(c.x - radius * 0.22, c.y - radius * 0.22);
    painter.circle_stroke(ring_c, radius * 0.68, st);
    painter.line_segment(
        [
            Pos2::new(ring_c.x + radius * 0.48, ring_c.y + radius * 0.48),
            Pos2::new(c.x + radius * 0.85, c.y + radius * 0.85),
        ],
        st,
    );
}

pub fn draw_plus_icon(painter: &egui::Painter, c: Pos2, arm: f32, color: Color32) {
    let st = Stroke::new(1.4_f32, color);
    painter.line_segment([Pos2::new(c.x - arm, c.y), Pos2::new(c.x + arm, c.y)], st);
    painter.line_segment([Pos2::new(c.x, c.y - arm), Pos2::new(c.x, c.y + arm)], st);
}

pub fn draw_close_x(painter: &egui::Painter, c: Pos2, arm: f32, color: Color32) {
    let st = Stroke::new(1.25_f32, color);
    painter.line_segment(
        [Pos2::new(c.x - arm, c.y - arm), Pos2::new(c.x + arm, c.y + arm)],
        st,
    );
    painter.line_segment(
        [Pos2::new(c.x + arm, c.y - arm), Pos2::new(c.x - arm, c.y + arm)],
        st,
    );
}

pub fn draw_swap_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.25_f32, color);
    painter.line_segment([Pos2::new(c.x - 4.5, c.y - 2.2), Pos2::new(c.x + 4.5, c.y - 2.2)], st);
    painter.line_segment([Pos2::new(c.x + 2.2, c.y - 4.2), Pos2::new(c.x + 4.5, c.y - 2.2)], st);
    painter.line_segment([Pos2::new(c.x - 4.5, c.y + 2.2), Pos2::new(c.x + 4.5, c.y + 2.2)], st);
    painter.line_segment([Pos2::new(c.x - 2.2, c.y + 4.2), Pos2::new(c.x - 4.5, c.y + 2.2)], st);
}

pub fn draw_code_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.3_f32, color);
    // Left angle '<'
    painter.line_segment([Pos2::new(c.x - 3.0, c.y - 2.8), Pos2::new(c.x - 5.4, c.y)], st);
    painter.line_segment([Pos2::new(c.x - 5.4, c.y), Pos2::new(c.x - 3.0, c.y + 2.8)], st);
    // Center slash '/'
    painter.line_segment([Pos2::new(c.x + 1.0, c.y - 3.8), Pos2::new(c.x - 1.0, c.y + 3.8)], st);
    // Right angle '>'
    painter.line_segment([Pos2::new(c.x + 3.0, c.y - 2.8), Pos2::new(c.x + 5.4, c.y)], st);
    painter.line_segment([Pos2::new(c.x + 5.4, c.y), Pos2::new(c.x + 3.0, c.y + 2.8)], st);
}

pub fn draw_split_side_icon(
    painter: &egui::Painter,
    c: Pos2,
    is_left: bool,
    stroke_color: Color32,
    fill_color: Color32,
) {
    let outer = Rect::from_center_size(c, egui::vec2(34.0, 22.0));
    let inner = outer.shrink(2.0);
    let mid_x = outer.center().x;
    let half = if is_left {
        Rect::from_min_max(inner.min, Pos2::new(mid_x - 1.0, inner.max.y))
    } else {
        Rect::from_min_max(Pos2::new(mid_x + 1.0, inner.min.y), inner.max)
    };
    painter.rect_filled(half, 2.0, fill_color);
    let st = Stroke::new(1.3_f32, stroke_color);
    painter.rect_stroke(outer, 4.0, st, egui::StrokeKind::Middle);
    painter.line_segment(
        [Pos2::new(mid_x, outer.min.y + 1.5), Pos2::new(mid_x, outer.max.y - 1.5)],
        st,
    );
}

pub fn draw_open_tab_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.25_f32, color);
    let r = Rect::from_center_size(c, egui::vec2(9.2, 8.2));
    painter.rect_stroke(r, 1.8, st, egui::StrokeKind::Middle);
    painter.line_segment(
        [Pos2::new(r.min.x, r.min.y + 2.6), Pos2::new(r.max.x, r.min.y + 2.6)],
        st,
    );
}

pub fn draw_sleep_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let pts: Vec<Pos2> = (0..=14)
        .map(|i| {
            let a = 0.55 + (i as f32 / 14.0) * (PI * 1.45);
            Pos2::new(c.x + a.cos() * 4.4, c.y + a.sin() * 4.4)
        })
        .collect();
    painter.add(Shape::line(pts, Stroke::new(1.3_f32, color)));
}

pub fn draw_download_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.35_f32, color);
    painter.line_segment([Pos2::new(c.x, c.y - 4.8), Pos2::new(c.x, c.y + 1.8)], st);
    painter.line_segment([Pos2::new(c.x - 3.1, c.y - 1.1), Pos2::new(c.x, c.y + 2.0)], st);
    painter.line_segment([Pos2::new(c.x + 3.1, c.y - 1.1), Pos2::new(c.x, c.y + 2.0)], st);
    painter.line_segment([Pos2::new(c.x - 4.8, c.y + 4.4), Pos2::new(c.x + 4.8, c.y + 4.4)], st);
}

pub fn draw_more_dots_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    for ox in [-4.0_f32, 0.0, 4.0] {
        painter.circle_filled(Pos2::new(c.x + ox, c.y), 1.35, color);
    }
}

/// Apple-style concentric acoustic soundwave logo for Vane Acoustics / Spatial Audio.
pub fn draw_acoustics_icon(painter: &egui::Painter, c: Pos2, size: f32, color: Color32) {
    let s = size / 12.0;
    let st = Stroke::new((1.45_f32 * s).max(1.1), color);
    // Center waveform bar triad (crisp, legible at 12px and 20px)
    let bars: &[(f32, f32)] = &[
        (-4.2, 2.6),
        (-2.1, 4.8),
        (0.0, 6.2),
        (2.1, 4.2),
        (4.2, 2.2),
    ];
    for &(dx, hh) in bars {
        let x = c.x + dx * s;
        painter.line_segment(
            [Pos2::new(x, c.y - hh * s), Pos2::new(x, c.y + hh * s)],
            st,
        );
    }
}

/// Distinct minimal geometric icon for each of the 9 Vane Acoustics modes.
pub fn draw_audio_mode_icon(
    painter: &egui::Painter,
    c: Pos2,
    mode: vane_core::AudioSpatialMode,
    color: Color32,
) {
    use vane_core::AudioSpatialMode;
    let st = Stroke::new(1.3_f32, color);
    match mode {
        AudioSpatialMode::Off => {
            painter.line_segment([Pos2::new(c.x - 5.0, c.y), Pos2::new(c.x + 5.0, c.y)], st);
        }
        AudioSpatialMode::DolbyCinema => {
            painter.circle_stroke(c, 5.2, st);
            painter.add(egui::Shape::closed_line(
                (0..12)
                    .map(|i| {
                        let a = (i as f32 / 12.0) * std::f32::consts::TAU;
                        Pos2::new(c.x + a.cos() * 5.2, c.y + a.sin() * 2.1)
                    })
                    .collect(),
                Stroke::new(1.0_f32, color),
            ));
        }
        AudioSpatialMode::ConcertHall => {
            painter.line_segment([Pos2::new(c.x - 5.0, c.y + 4.0), Pos2::new(c.x + 5.0, c.y + 4.0)], st);
            let pts: Vec<Pos2> = (0..=8)
                .map(|i| {
                    let t = std::f32::consts::PI * (i as f32 / 8.0);
                    Pos2::new(c.x - t.cos() * 4.5, c.y + 4.0 - t.sin() * 7.2)
                })
                .collect();
            painter.add(egui::Shape::line(pts, st));
        }
        AudioSpatialMode::StudioClarity => {
            let r = egui::Rect::from_center_size(Pos2::new(c.x, c.y - 1.5), Vec2::new(4.2, 6.2));
            painter.rect_stroke(r, 2.1, st, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(c.x, c.y + 1.8), Pos2::new(c.x, c.y + 4.8)], st);
            painter.line_segment([Pos2::new(c.x - 2.8, c.y + 4.8), Pos2::new(c.x + 2.8, c.y + 4.8)], st);
        }
        AudioSpatialMode::LiveStage => {
            // Spotlight cone from top center onto stage floor
            painter.line_segment([Pos2::new(c.x, c.y - 4.8), Pos2::new(c.x - 4.8, c.y + 3.8)], st);
            painter.line_segment([Pos2::new(c.x, c.y - 4.8), Pos2::new(c.x + 4.8, c.y + 3.8)], st);
            painter.line_segment([Pos2::new(c.x - 5.2, c.y + 4.0), Pos2::new(c.x + 5.2, c.y + 4.0)], st);
            painter.circle_filled(Pos2::new(c.x, c.y + 1.0), 1.4, color);
        }
        AudioSpatialMode::BassBoost => {
            painter.circle_stroke(c, 5.2, st);
            painter.circle_stroke(c, 2.6, Stroke::new(1.1_f32, color));
            painter.circle_filled(c, 1.1, color);
        }
        AudioSpatialMode::AcousticLounge => {
            let pts: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0;
                    Pos2::new(c.x - 5.0 + t * 10.0, c.y + (t * std::f32::consts::TAU).sin() * 3.2)
                })
                .collect();
            painter.add(egui::Shape::line(pts, st));
        }
        AudioSpatialMode::NightMode => {
            painter.circle_stroke(c, 4.6, st);
            painter.circle_filled(Pos2::new(c.x + 2.0, c.y - 1.4), 3.3, Color32::TRANSPARENT);
            painter.line_segment([Pos2::new(c.x - 1.0, c.y - 4.2), Pos2::new(c.x + 1.6, c.y + 3.4)], Stroke::new(1.1_f32, color));
        }
        AudioSpatialMode::Custom => {
            for (dx, ky) in [(-3.6_f32, -2.0_f32), (0.0, 2.2), (3.6, -0.8)] {
                painter.line_segment([Pos2::new(c.x + dx, c.y - 4.5), Pos2::new(c.x + dx, c.y + 4.5)], Stroke::new(1.1_f32, color));
                painter.circle_filled(Pos2::new(c.x + dx, c.y + ky), 1.6, color);
            }
        }
    }
}

/// Loads the embedded photorealistic 3D acoustic studio backdrop once into an egui texture.
pub fn load_stage_3d_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    const STAGE_PNG: &[u8] = include_bytes!("../../../assets/audio/stage_3d.png");
    let (w, h, rgba) = vane_engine::decode_png_rgba_full(STAGE_PNG)?;
    let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    Some(ctx.load_texture("vane_stage_3d_bg", img, egui::TextureOptions::LINEAR))
}

/// Photorealistic 3D Speaker & Vocal Stage Simulator combining the embedded studio
/// backdrop with real-time 32-band WASAPI FFT reactive subwoofer, vocal spotlight,
/// and tweeter wavefront overlays.
#[allow(clippy::too_many_arguments)]
pub fn draw_speaker_stage_map(
    painter: &egui::Painter,
    rect: egui::Rect,
    stage_bg: Option<&egui::TextureHandle>,
    bands: &[f32; 32],
    width_pct: u16,
    stage_depth: u16,
    tweeter_air: i8,
    sub_bass: i8,
    lr_balance: i8,
    live_level: f32,
    p: Palette,
) {
    let bg = Color32::from_rgb(0x0D, 0x11, 0x18);
    painter.rect_filled(rect, 12.0, bg);

    // Draw embedded photorealistic 3D studio backdrop clipped cleanly inside rounded card
    if let Some(tex) = stage_bg {
        let uv = egui::Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));
        painter.image(tex.id(), rect, uv, Color32::WHITE);
        // Subtle atmospheric depth vignette scrim for crisp foreground legibility
        painter.rect_filled(rect, 12.0, Color32::from_rgba_unmultiplied(8, 12, 20, 62));
    }

    let bass_e = (bands[0..5].iter().sum::<f32>() / 5.0).max(live_level * 0.6).clamp(0.0, 1.0);
    let mid_e = (bands[8..18].iter().sum::<f32>() / 10.0).max(live_level * 0.5).clamp(0.0, 1.0);
    let high_e = (bands[22..32].iter().sum::<f32>() / 10.0).max(live_level * 0.35).clamp(0.0, 1.0);

    let cx = rect.center().x;
    let depth_t = (stage_depth as f32 / 100.0).clamp(0.0, 1.0);
    let w_t = (width_pct as f32 / 200.0).clamp(0.25, 1.0);
    let bal_t = (lr_balance as f32 / 100.0).clamp(-1.0, 1.0);
    let l_gain = (1.0 - bal_t.max(0.0)).clamp(0.22, 1.0);
    let r_gain = (1.0 + bal_t.min(0.0)).clamp(0.22, 1.0);

    // Volumetric overhead vocal spotlight cone (reacts to mid-range energy + stage depth)
    let voc_x = cx + bal_t * (rect.width() * 0.16);
    let voc_y = rect.max.y - 26.0 - depth_t * (rect.height() * 0.30);
    let voc_pos = Pos2::new(voc_x, voc_y);
    let beam_alpha = (22.0 + mid_e * 52.0).clamp(16.0, 84.0) as u8;
    let beam_top = Pos2::new(cx, rect.min.y);
    painter.add(egui::Shape::convex_polygon(
        vec![
            beam_top + Vec2::new(-18.0, 0.0),
            beam_top + Vec2::new(18.0, 0.0),
            Pos2::new(voc_pos.x + 58.0, voc_pos.y + 18.0),
            Pos2::new(voc_pos.x - 58.0, voc_pos.y + 18.0),
        ],
        Color32::from_rgba_unmultiplied(110, 231, 183, beam_alpha / 3),
        Stroke::NONE,
    ));

    // Subwoofer cabinet front-center bass shockwave rings (aligned with studio sub)
    let sub_pos = Pos2::new(cx, rect.max.y - 46.0);
    let sub_drive = (1.0 + (sub_bass as f32 * 0.035) + bass_e * 0.72).clamp(0.65, 1.9);
    for ring_i in 0..3 {
        let rr = (14.0 + ring_i as f32 * 13.0) * sub_drive;
        let alpha = ((52.0 - ring_i as f32 * 14.0) * (0.45 + bass_e * 0.9)).clamp(8.0, 120.0) as u8;
        painter.circle_stroke(
            sub_pos,
            rr,
            Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(244, 114, 182, alpha)),
        );
    }
    painter.circle_filled(
        sub_pos,
        7.5 + bass_e * 4.5,
        Color32::from_rgba_unmultiplied(244, 114, 182, (46.0 + bass_e * 95.0) as u8),
    );
    painter.circle_stroke(sub_pos, 6.2, Stroke::new(1.3_f32, Color32::from_rgb(249, 168, 212)));

    // Left & Right studio monitor tweeter wavefront arcs (aligned with L/R monitor speakers)
    let spk_l = Pos2::new(rect.min.x + rect.width() * (0.115 + (1.0 - w_t) * 0.03), rect.min.y + rect.height() * 0.41);
    let spk_r = Pos2::new(rect.max.x - rect.width() * (0.115 + (1.0 - w_t) * 0.03), rect.min.y + rect.height() * 0.41);
    let tw_boost = ((0.55 + tweeter_air as f32 * 0.045) + high_e * 0.85).clamp(0.3, 1.7);
    for (pos, g, dir, lbl) in [(spk_l, l_gain, 1.0_f32, "L"), (spk_r, r_gain, -1.0_f32, "R")] {
        let glow_a = ((55.0 + high_e * 95.0) * g * tw_boost.min(1.3)).clamp(18.0, 185.0) as u8;
        painter.circle_filled(pos, 16.0 * g + high_e * 7.0, p.accent.gamma_multiply(0.22 * g));
        painter.circle_stroke(
            pos,
            9.5,
            Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(125, 211, 252, glow_a)),
        );
        // Radiating acoustic wavefront arcs toward listener
        for wi in 1..=3 {
            let rad = 16.0 + wi as f32 * 13.0 * tw_boost.clamp(0.7, 1.25);
            let wa = ((75.0 - wi as f32 * 18.0) * g * (0.4 + high_e * 0.9)).clamp(10.0, 130.0) as u8;
            let pts: Vec<Pos2> = (0..=14)
                .map(|k| {
                    let ang = -0.62 + (k as f32 / 14.0) * 1.24;
                    Pos2::new(pos.x + dir * ang.cos() * rad, pos.y + ang.sin() * rad)
                })
                .collect();
            painter.add(egui::Shape::line(
                pts,
                Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(125, 211, 252, wa)),
            ));
        }
        painter.text(
            pos + Vec2::new(0.0, -16.0),
            egui::Align2::CENTER_CENTER,
            lbl,
            egui::FontId::proportional(9.5),
            Color32::from_rgb(224, 242, 254),
        );
    }

    // Vocal / Singer stage focal node with soft emerald halo
    let voc_rad = 12.0 + mid_e * 11.0;
    painter.circle_filled(
        voc_pos,
        voc_rad + 9.0,
        Color32::from_rgba_unmultiplied(52, 211, 153, (32.0 + mid_e * 78.0) as u8),
    );
    painter.circle_filled(voc_pos, 5.8, Color32::from_rgb(52, 211, 153));
    painter.circle_stroke(voc_pos, 8.2, Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(167, 243, 208, 175)));
    painter.text(
        voc_pos + Vec2::new(0.0, 15.0),
        egui::Align2::CENTER_CENTER,
        "VOCAL",
        egui::FontId::proportional(8.8),
        Color32::from_rgb(209, 250, 229),
    );

    // Subtle crisp glass rim border + audiophile corner HUD tags
    painter.rect_stroke(
        rect,
        12.0,
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(226, 232, 240, 48)),
        egui::StrokeKind::Inside,
    );
    let badge_l = egui::Rect::from_min_size(Pos2::new(rect.min.x + 10.0, rect.min.y + 8.0), Vec2::new(104.0, 18.0));
    painter.rect_filled(badge_l, 9.0, Color32::from_rgba_unmultiplied(15, 23, 42, 168));
    painter.text(
        badge_l.center(),
        egui::Align2::CENTER_CENTER,
        "3D STAGE · HRTF",
        egui::FontId::proportional(8.8),
        Color32::from_rgb(226, 232, 240),
    );
    let hud_r_txt = format!("W:{width_pct}%  D:{stage_depth}%");
    let badge_r = egui::Rect::from_min_size(Pos2::new(rect.max.x - 104.0, rect.min.y + 8.0), Vec2::new(94.0, 18.0));
    painter.rect_filled(badge_r, 9.0, Color32::from_rgba_unmultiplied(15, 23, 42, 168));
    painter.text(
        badge_r.center(),
        egui::Align2::CENTER_CENTER,
        hud_r_txt,
        egui::FontId::proportional(8.8),
        Color32::from_rgb(186, 230, 253),
    );
}

pub fn draw_settings_icon(painter: &egui::Painter, c: Pos2, kind: SettingsIcon, color: Color32) {
    let st = Stroke::new(1.55_f32, color);
    match kind {
        SettingsIcon::General => {
            // Sliders icon
            for (dy, knob_x) in [(-3.4_f32, -2.0_f32), (0.0, 2.2), (3.4, -1.0)] {
                painter.line_segment(
                    [Pos2::new(c.x - 5.2, c.y + dy), Pos2::new(c.x + 5.2, c.y + dy)],
                    st,
                );
                painter.circle_filled(Pos2::new(c.x + knob_x, c.y + dy), 1.5, color);
            }
        }
        SettingsIcon::Appearance => {
            // Palette ring with 3 tiny dots
            painter.circle_stroke(c, 5.2, st);
            painter.circle_filled(Pos2::new(c.x - 1.8, c.y - 1.6), 1.0, color);
            painter.circle_filled(Pos2::new(c.x + 1.8, c.y - 1.6), 1.0, color);
            painter.circle_filled(Pos2::new(c.x, c.y + 2.0), 1.1, color);
        }
        SettingsIcon::Vault => {
            // Precision padlock + keyhole
            let body = Rect::from_center_size(Pos2::new(c.x, c.y + 1.8), egui::vec2(8.6, 6.4));
            painter.rect_stroke(body, 1.8, st, egui::StrokeKind::Middle);
            painter.add(Shape::line(
                vec![
                    Pos2::new(c.x - 2.6, c.y - 1.4),
                    Pos2::new(c.x - 2.6, c.y - 3.6),
                    Pos2::new(c.x - 1.6, c.y - 4.8),
                    Pos2::new(c.x + 1.6, c.y - 4.8),
                    Pos2::new(c.x + 2.6, c.y - 3.6),
                    Pos2::new(c.x + 2.6, c.y - 1.4),
                ],
                st,
            ));
            painter.circle_filled(Pos2::new(c.x, c.y + 1.9), 1.05, color);
        }
        SettingsIcon::Privacy => {
            let pts = vec![
                Pos2::new(c.x, c.y - 5.5),
                Pos2::new(c.x + 4.6, c.y - 3.6),
                Pos2::new(c.x + 4.0, c.y + 1.0),
                Pos2::new(c.x, c.y + 5.5),
                Pos2::new(c.x - 4.0, c.y + 1.0),
                Pos2::new(c.x - 4.6, c.y - 3.6),
                Pos2::new(c.x, c.y - 5.5),
            ];
            painter.add(Shape::line(pts, st));
            painter.line_segment(
                [Pos2::new(c.x - 1.8, c.y + 0.1), Pos2::new(c.x - 0.3, c.y + 1.7)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - 0.3, c.y + 1.7), Pos2::new(c.x + 2.2, c.y - 1.4)],
                st,
            );
        }
        SettingsIcon::Downloads => {
            draw_download_icon(painter, c, color);
        }
        SettingsIcon::Media => {
            draw_acoustics_icon(painter, c, 10.5, color);
        }
        SettingsIcon::Pdf => {
            // Clean document page with folded corner & 2 text lines
            let pts = vec![
                Pos2::new(c.x - 4.0, c.y - 5.4),
                Pos2::new(c.x + 1.4, c.y - 5.4),
                Pos2::new(c.x + 4.0, c.y - 2.8),
                Pos2::new(c.x + 4.0, c.y + 5.4),
                Pos2::new(c.x - 4.0, c.y + 5.4),
                Pos2::new(c.x - 4.0, c.y - 5.4),
            ];
            painter.add(Shape::line(pts, st));
            painter.line_segment(
                [Pos2::new(c.x - 2.1, c.y + 0.4), Pos2::new(c.x + 2.1, c.y + 0.4)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - 2.1, c.y + 2.8), Pos2::new(c.x + 1.2, c.y + 2.8)],
                st,
            );
        }
        SettingsIcon::Tabs => {
            let r = Rect::from_center_size(c, egui::vec2(10.8, 8.8));
            painter.rect_stroke(r, 2.0, st, egui::StrokeKind::Middle);
            painter.line_segment(
                [Pos2::new(r.min.x, r.min.y + 3.0), Pos2::new(r.max.x, r.min.y + 3.0)],
                st,
            );
            painter.line_segment(
                [Pos2::new(c.x - 1.2, r.min.y), Pos2::new(c.x - 1.2, r.min.y + 3.0)],
                st,
            );
        }
        SettingsIcon::Extensions => {
            let d = 4.2_f32;
            let gap = 1.6_f32;
            for (ox, oy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let sq = Rect::from_center_size(
                    Pos2::new(c.x + ox * (d * 0.5 + gap * 0.5), c.y + oy * (d * 0.5 + gap * 0.5)),
                    Vec2::splat(d),
                );
                painter.rect_stroke(sq, 1.1, st, egui::StrokeKind::Middle);
            }
        }
        SettingsIcon::About => {
            painter.circle_stroke(c, 5.2, st);
            painter.circle_filled(Pos2::new(c.x, c.y - 2.3), 0.9, color);
            painter.line_segment(
                [Pos2::new(c.x, c.y - 0.3), Pos2::new(c.x, c.y + 2.8)],
                st,
            );
        }
    }
}

pub fn draw_play_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let pts = vec![
        Pos2::new(c.x - 2.8, c.y - 4.0),
        Pos2::new(c.x + 3.8, c.y),
        Pos2::new(c.x - 2.8, c.y + 4.0),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// 4-point Gemini-inspired sparkle icon for the right-side AI assistant panel.
pub fn draw_sparkle_icon(painter: &egui::Painter, c: Pos2, radius: f32, color: Color32) {
    let inner = radius * 0.28;
    let pts = vec![
        Pos2::new(c.x, c.y - radius),
        Pos2::new(c.x + inner, c.y - inner),
        Pos2::new(c.x + radius, c.y),
        Pos2::new(c.x + inner, c.y + inner),
        Pos2::new(c.x, c.y + radius),
        Pos2::new(c.x - inner, c.y + inner),
        Pos2::new(c.x - radius, c.y),
        Pos2::new(c.x - inner, c.y - inner),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// Minimalist camera/lens frame icon for Google Lens visual search.
pub fn draw_lens_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.3_f32, color);
    let r = 4.9_f32;
    let seg = 2.6_f32;
    for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let corner = Pos2::new(c.x + sx * r, c.y + sy * r);
        painter.line_segment([corner, Pos2::new(corner.x - sx * seg, corner.y)], st);
        painter.line_segment([corner, Pos2::new(corner.x, corner.y - sy * seg)], st);
    }
    painter.circle_filled(c, 1.85, color);
}

pub fn draw_pause_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let left = Rect::from_min_max(Pos2::new(c.x - 3.2, c.y - 3.8), Pos2::new(c.x - 1.1, c.y + 3.8));
    let right = Rect::from_min_max(Pos2::new(c.x + 1.1, c.y - 3.8), Pos2::new(c.x + 3.2, c.y + 3.8));
    painter.rect_filled(left, 0.8, color);
    painter.rect_filled(right, 0.8, color);
}

pub fn draw_prev_track_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.line_segment(
        [Pos2::new(c.x - 3.2, c.y - 3.4), Pos2::new(c.x - 3.2, c.y + 3.4)],
        Stroke::new(1.4_f32, color),
    );
    let pts = vec![
        Pos2::new(c.x + 3.2, c.y - 3.2),
        Pos2::new(c.x - 2.0, c.y),
        Pos2::new(c.x + 3.2, c.y + 3.2),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn draw_next_track_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    painter.line_segment(
        [Pos2::new(c.x + 3.2, c.y - 3.4), Pos2::new(c.x + 3.2, c.y + 3.4)],
        Stroke::new(1.4_f32, color),
    );
    let pts = vec![
        Pos2::new(c.x - 3.2, c.y - 3.2),
        Pos2::new(c.x + 2.0, c.y),
        Pos2::new(c.x - 3.2, c.y + 3.2),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub fn draw_volume_icon(painter: &egui::Painter, c: Pos2, muted: bool, color: Color32) {
    let body = vec![
        Pos2::new(c.x - 4.2, c.y - 1.6),
        Pos2::new(c.x - 2.2, c.y - 1.6),
        Pos2::new(c.x + 0.4, c.y - 3.8),
        Pos2::new(c.x + 0.4, c.y + 3.8),
        Pos2::new(c.x - 2.2, c.y + 1.6),
        Pos2::new(c.x - 4.2, c.y + 1.6),
    ];
    painter.add(Shape::convex_polygon(body, color, Stroke::NONE));
    let st = Stroke::new(1.25_f32, color);
    if muted {
        painter.line_segment(
            [Pos2::new(c.x + 2.0, c.y - 2.0), Pos2::new(c.x + 5.0, c.y + 2.0)],
            st,
        );
        painter.line_segment(
            [Pos2::new(c.x + 5.0, c.y - 2.0), Pos2::new(c.x + 2.0, c.y + 2.0)],
            st,
        );
    } else {
        let arc1: Vec<Pos2> = (0..=6)
            .map(|i| {
                let a = -0.85 + (i as f32 / 6.0) * 1.7;
                Pos2::new(c.x + 0.4 + a.cos() * 2.8, c.y + a.sin() * 2.8)
            })
            .collect();
        painter.add(Shape::line(arc1, st));
    }
}

pub fn draw_private_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.3_f32, color);
    painter.line_segment(
        [Pos2::new(c.x - 5.4, c.y + 0.2), Pos2::new(c.x + 5.4, c.y + 0.2)],
        st,
    );
    let hat = vec![
        Pos2::new(c.x - 3.6, c.y + 0.2),
        Pos2::new(c.x - 2.2, c.y - 4.2),
        Pos2::new(c.x + 2.2, c.y - 4.2),
        Pos2::new(c.x + 3.6, c.y + 0.2),
    ];
    painter.add(Shape::convex_polygon(hat, color, Stroke::NONE));
    painter.circle_stroke(Pos2::new(c.x - 2.5, c.y + 3.0), 1.9, st);
    painter.circle_stroke(Pos2::new(c.x + 2.5, c.y + 3.0), 1.9, st);
    painter.line_segment(
        [Pos2::new(c.x - 0.6, c.y + 3.0), Pos2::new(c.x + 0.6, c.y + 3.0)],
        st,
    );
}

/// Crisp minimalist New Tab icon: rounded browser tab frame with centered plus.
pub fn draw_newtab_icon(painter: &egui::Painter, c: Pos2, size: f32, color: Color32) {
    let half = size * 0.44;
    let rect = Rect::from_center_size(c, Vec2::splat(half * 2.0));
    let st = Stroke::new(1.3_f32, color);
    painter.rect_stroke(rect, 3.4, st, egui::StrokeKind::Inside);
    let arm = (half * 0.46).max(2.6);
    painter.line_segment([Pos2::new(c.x - arm, c.y), Pos2::new(c.x + arm, c.y)], st);
    painter.line_segment([Pos2::new(c.x, c.y - arm), Pos2::new(c.x, c.y + arm)], st);
}

/// Crisp vector Picture-in-Picture icon: outer frame with bottom-right floating mini player.
pub fn draw_pip_icon(painter: &egui::Painter, c: Pos2, active: bool, color: Color32) {
    let outer = Rect::from_center_size(c, egui::vec2(13.0, 10.0));
    let st = Stroke::new(1.3_f32, color);
    painter.rect_stroke(outer, 2.0, st, egui::StrokeKind::Middle);
    let mini = Rect::from_min_max(
        Pos2::new(outer.max.x - 6.0, outer.max.y - 4.8),
        Pos2::new(outer.max.x - 1.5, outer.max.y - 1.5),
    );
    if active {
        painter.rect_filled(mini, 1.0, color);
    } else {
        painter.rect_filled(mini, 1.0, color.gamma_multiply(0.85));
    }
}

/// Small vector folder glyph for Downloads / Open Folder controls.
#[allow(dead_code)]
pub fn draw_folder_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.3_f32, color);
    let r = Rect::from_center_size(Pos2::new(c.x, c.y + 0.8), egui::vec2(12.0, 8.6));
    painter.rect_stroke(r, 1.8, st, egui::StrokeKind::Middle);
    let tab = Rect::from_min_size(Pos2::new(r.min.x, r.min.y - 2.0), egui::vec2(5.2, 2.4));
    painter.rect_filled(tab, 1.0, color);
}

/// Small stacked tab-group glyph for creating / displaying tab groups.
pub fn draw_group_icon(painter: &egui::Painter, c: Pos2, color: Color32) {
    let st = Stroke::new(1.25_f32, color);
    let front = Rect::from_center_size(Pos2::new(c.x - 1.0, c.y + 1.0), egui::vec2(8.5, 7.0));
    painter.rect_stroke(front, 1.6, st, egui::StrokeKind::Middle);
    painter.line_segment(
        [
            Pos2::new(front.min.x + 2.0, front.min.y - 2.2),
            Pos2::new(front.max.x + 2.2, front.min.y - 2.2),
        ],
        st,
    );
    painter.line_segment(
        [
            Pos2::new(front.max.x + 2.2, front.min.y - 2.2),
            Pos2::new(front.max.x + 2.2, front.max.y - 2.0),
        ],
        st,
    );
}

/// Clean minimalist globe icon (outer circle + equator + meridian ellipse).
pub fn draw_globe_icon(painter: &egui::Painter, c: Pos2, radius: f32, color: Color32) {
    let st = Stroke::new(1.15_f32, color);
    painter.circle_stroke(c, radius, st);
    painter.line_segment(
        [
            Pos2::new(c.x - radius * 0.94, c.y),
            Pos2::new(c.x + radius * 0.94, c.y),
        ],
        st,
    );
    let mut left_arc = Vec::with_capacity(13);
    let mut right_arc = Vec::with_capacity(13);
    for i in 0..=12 {
        let t = -PI * 0.5 + (i as f32 / 12.0) * PI;
        let y = c.y + t.sin() * radius;
        let x_off = t.cos() * radius * 0.48;
        left_arc.push(Pos2::new(c.x - x_off, y));
        right_arc.push(Pos2::new(c.x + x_off, y));
    }
    painter.add(egui::Shape::line(left_arc, st));
    painter.add(egui::Shape::line(right_arc, st));
}

pub fn draw_star_icon(painter: &egui::Painter, c: Pos2, radius: f32, filled: bool, color: Color32) {
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let r = if i % 2 == 0 { radius } else { radius * 0.44 };
        let a = -PI * 0.5 + (i as f32) * (PI / 5.0);
        pts.push(Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r));
    }
    if filled {
        painter.add(Shape::convex_polygon(pts, color, Stroke::new(0.8_f32, color)));
    } else {
        pts.push(pts[0]);
        painter.add(Shape::line(pts, Stroke::new(1.25_f32, color)));
    }
}

pub fn draw_animated_chevron(painter: &egui::Painter, c: Pos2, open_t: f32, color: Color32) {
    let angle = open_t.clamp(0.0, 1.0) * PI * 0.5;
    let rot = |dx: f32, dy: f32| -> Pos2 {
        Pos2::new(
            c.x + dx * angle.cos() - dy * angle.sin(),
            c.y + dx * angle.sin() + dy * angle.cos(),
        )
    };
    let st = Stroke::new(1.35_f32, color);
    painter.line_segment([rot(-1.8, -3.4), rot(1.8, 0.0)], st);
    painter.line_segment([rot(1.8, 0.0), rot(-1.8, 3.4)], st);
}

pub fn draw_theme_icon(painter: &egui::Painter, c: Pos2, dark_mode: bool, color: Color32) {
    let st = Stroke::new(1.3_f32, color);
    if dark_mode {
        let pts: Vec<Pos2> = (0..=14)
            .map(|i| {
                let a = 0.55 + (i as f32 / 14.0) * (PI * 1.45);
                Pos2::new(c.x + a.cos() * 4.8, c.y + a.sin() * 4.8)
            })
            .collect();
        painter.add(Shape::line(pts, st));
    } else {
        painter.circle_stroke(c, 2.7, st);
        for k in 0..8 {
            let a = k as f32 * PI * 0.25;
            painter.line_segment(
                [
                    Pos2::new(c.x + a.cos() * 4.4, c.y + a.sin() * 4.4),
                    Pos2::new(c.x + a.cos() * 6.0, c.y + a.sin() * 6.0),
                ],
                st,
            );
        }
    }
}

pub fn draw_win_caption_btn(
    ui: &mut egui::Ui,
    kind: WinBtn,
    width: f32,
    height: f32,
    p: Palette,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let pressed = resp.is_pointer_button_down_on();
    let ht = motion::snappy_hover_t(ui.ctx(), resp.id.with("win_hov"), resp.hovered() || pressed);
    let draw_rect = if pressed { rect.shrink(1.0) } else { rect };

    if ht > 0.01 {
        let target_bg = match kind {
            WinBtn::Close => {
                if pressed {
                    lerp_color(p.close_hover, Color32::BLACK, 0.16)
                } else {
                    p.close_hover
                }
            }
            _ => {
                if pressed {
                    p.surface_active
                } else {
                    p.surface_hover
                }
            }
        };
        ui.painter()
            .rect_filled(draw_rect, 7.0, lerp_color(Color32::TRANSPARENT, target_bg, ht));
    }

    let fg = match kind {
        WinBtn::Close => lerp_color(p.ink_muted, Color32::WHITE, ht),
        _ => lerp_color(p.ink_muted, p.ink, ht),
    };
    let stroke = Stroke::new(1.25_f32, fg);
    let c = draw_rect.center();

    match kind {
        WinBtn::Minimize => {
            ui.painter().line_segment(
                [Pos2::new(c.x - 4.8, c.y + 0.5), Pos2::new(c.x + 4.8, c.y + 0.5)],
                stroke,
            );
        }
        WinBtn::Maximize { is_maximized: false } => {
            let r = Rect::from_center_size(c, egui::vec2(9.0, 9.0));
            ui.painter()
                .rect_stroke(r, 1.2, stroke, egui::StrokeKind::Middle);
        }
        WinBtn::Maximize { is_maximized: true } => {
            let back = Rect::from_min_size(Pos2::new(c.x - 2.3, c.y - 4.6), egui::vec2(7.2, 7.2));
            ui.painter()
                .line_segment([back.min, Pos2::new(back.max.x, back.min.y)], stroke);
            ui.painter()
                .line_segment([Pos2::new(back.max.x, back.min.y), back.max], stroke);
            let front = Rect::from_min_size(Pos2::new(c.x - 4.6, c.y - 2.3), egui::vec2(7.2, 7.2));
            ui.painter()
                .rect_stroke(front, 1.2, stroke, egui::StrokeKind::Middle);
        }
        WinBtn::Close => {
            let d = 4.4_f32;
            ui.painter()
                .line_segment([Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)], stroke);
            ui.painter()
                .line_segment([Pos2::new(c.x + d, c.y - d), Pos2::new(c.x - d, c.y + d)], stroke);
        }
    }

    resp
}
