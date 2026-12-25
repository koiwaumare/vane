//! Interactive HSV Color Wheel, Value slider, and curated theme presets for Vane Settings.

use eframe::egui::{self, Color32, CornerRadius, Painter, Pos2, Rect, Sense, Stroke, Vec2};

#[derive(Debug, Clone, Copy)]
pub struct RecommendedTheme {
    pub name: &'static str,
    pub accent: &'static str,
    pub sidebar: &'static str,
    pub tab: &'static str,
    pub handle: &'static str,
}

pub const RECOMMENDED_THEMES: &[RecommendedTheme] = &[
    RecommendedTheme {
        name: "Cobalt",
        accent: "#2563EB",
        sidebar: "#E6EEFA",
        tab: "#FFFFFF",
        handle: "#3B6CF5",
    },
    RecommendedTheme {
        name: "Rosewood",
        accent: "#D94E7A",
        sidebar: "#FAE8EE",
        tab: "#FFFFFF",
        handle: "#C23B66",
    },
    RecommendedTheme {
        name: "Forest",
        accent: "#1E8A62",
        sidebar: "#E4F2EC",
        tab: "#FFFFFF",
        handle: "#1B7A57",
    },
    RecommendedTheme {
        name: "Iris",
        accent: "#6D56D6",
        sidebar: "#EEEAFA",
        tab: "#FFFFFF",
        handle: "#5B44C4",
    },
    RecommendedTheme {
        name: "Graphite",
        accent: "#334155",
        sidebar: "#EFF1F5",
        tab: "#FFFFFF",
        handle: "#475569",
    },
    RecommendedTheme {
        name: "Terracotta",
        accent: "#C25934",
        sidebar: "#F8ECE6",
        tab: "#FFFFFF",
        handle: "#B54D29",
    },
    RecommendedTheme {
        name: "Teal",
        accent: "#0E8A9E",
        sidebar: "#E3F2F5",
        tab: "#FFFFFF",
        handle: "#0B7688",
    },
    RecommendedTheme {
        name: "Plum",
        accent: "#8A3FA0",
        sidebar: "#F3E9F7",
        tab: "#FFFFFF",
        handle: "#7A348F",
    },
];

pub fn rgb_to_hsv(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;
    let h = if delta < 1e-5 {
        0.0
    } else if (max - rf).abs() < 1e-5 {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max - gf).abs() < 1e-5 {
        60.0 * ((bf - rf) / delta + 2.0)
    } else {
        60.0 * ((rf - gf) / delta + 4.0)
    };
    let s = if max < 1e-5 { 0.0 } else { delta / max };
    (h, s, max)
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> Color32 {
    let c = v * s;
    let hp = (h.rem_euclid(360.0)) / 60.0;
    let x = c * (1.0 - (hp.rem_euclid(2.0) - 1.0).abs());
    let (r1, g1, b1) = match hp as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = v - c;
    Color32::from_rgb(
        ((r1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((g1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
        ((b1 + m).clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

pub fn color_to_hex(c: Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r(), c.g(), c.b())
}

/// Draws a smooth interactive HSV Color Wheel + vertical Value (brightness) bar.
/// Returns `Some(new_hex)` while dragged or clicked.
pub fn show_hsv_color_wheel(
    ui: &mut egui::Ui,
    id_salt: &str,
    current: Color32,
    border_col: Color32,
) -> Option<String> {
    let wheel_size = 136.0_f32;
    let bar_w = 16.0_f32;
    let gap = 14.0_f32;
    let total = Vec2::new(wheel_size + gap + bar_w, wheel_size);

    let (rect, _) = ui.allocate_exact_size(total, Sense::hover());
    let wheel_rect = Rect::from_min_size(rect.min, Vec2::splat(wheel_size));
    let bar_rect = Rect::from_min_size(
        Pos2::new(wheel_rect.max.x + gap, rect.min.y + 4.0),
        Vec2::new(bar_w, wheel_size - 8.0),
    );

    let wheel_resp = ui.interact(wheel_rect, ui.id().with((id_salt, "wheel")), Sense::click_and_drag());
    let bar_resp = ui.interact(bar_rect, ui.id().with((id_salt, "val")), Sense::click_and_drag());

    let (mut h, mut s, mut v) = rgb_to_hsv(current.r(), current.g(), current.b());
    let center = wheel_rect.center();
    let radius = wheel_size * 0.5 - 2.0;

    // Cache wheel texture per quantized brightness so dragging stays ultra-fast
    let v_key = (v * 20.0).round().clamp(1.0, 20.0) as i32;
    let tex_id = ui.id().with((id_salt, "wheel_tex", v_key));
    let tex_opt: Option<egui::TextureHandle> = ui.ctx().data(|d| d.get_temp(tex_id));
    let tex = tex_opt.unwrap_or_else(|| {
        let px = 128usize;
        let mut pixels = vec![Color32::TRANSPARENT; px * px];
        let v_q = v_key as f32 / 20.0;
        let half = px as f32 * 0.5;
        for y in 0..px {
            for x in 0..px {
                let dx = (x as f32 + 0.5 - half) / half;
                let dy = (y as f32 + 0.5 - half) / half;
                let dist = dx.hypot(dy);
                if dist <= 1.0 {
                    let hue = dy.atan2(dx).to_degrees().rem_euclid(360.0);
                    let sat = dist.clamp(0.0, 1.0);
                    let mut c = hsv_to_rgb(hue, sat, v_q);
                    if dist > 0.97 {
                        let a = ((1.0 - dist) / 0.03).clamp(0.0, 1.0);
                        c = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a * 255.0) as u8);
                    }
                    pixels[y * px + x] = c;
                }
            }
        }
        let img = egui::ColorImage {
            size: [px, px],
            pixels,
        };
        let handle = ui
            .ctx()
            .load_texture(format!("vane_wheel_{v_key}"), img, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(tex_id, handle.clone()));
        handle
    });

    let mut changed = false;
    if (wheel_resp.clicked() || wheel_resp.dragged()) && wheel_resp.interact_pointer_pos().is_some() {
        let p = wheel_resp.interact_pointer_pos().unwrap();
        let dx = p.x - center.x;
        let dy = p.y - center.y;
        h = dy.atan2(dx).to_degrees().rem_euclid(360.0);
        s = (dx.hypot(dy) / radius).clamp(0.0, 1.0);
        changed = true;
    }
    if (bar_resp.clicked() || bar_resp.dragged()) && bar_resp.interact_pointer_pos().is_some() {
        let p = bar_resp.interact_pointer_pos().unwrap();
        let t = 1.0 - ((p.y - bar_rect.min.y) / bar_rect.height()).clamp(0.0, 1.0);
        v = t.clamp(0.08, 1.0);
        changed = true;
    }

    let painter: &Painter = ui.painter();
    painter.image(
        tex.id(),
        wheel_rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
    painter.circle_stroke(center, radius, Stroke::new(1.0_f32, border_col));

    // Wheel selector thumb
    let rad = h.to_radians();
    let thumb_pos = Pos2::new(
        center.x + rad.cos() * (s * radius),
        center.y + rad.sin() * (s * radius),
    );
    painter.circle_filled(thumb_pos, 7.0, hsv_to_rgb(h, s, v));
    painter.circle_stroke(thumb_pos, 7.0, Stroke::new(2.0_f32, Color32::WHITE));
    painter.circle_stroke(thumb_pos, 8.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 80)));

    // Value bar gradient segments
    let steps = 20;
    let step_h = bar_rect.height() / steps as f32;
    for i in 0..steps {
        let tv = 1.0 - (i as f32 + 0.5) / steps as f32;
        let seg = Rect::from_min_max(
            Pos2::new(bar_rect.min.x, bar_rect.min.y + i as f32 * step_h),
            Pos2::new(bar_rect.max.x, bar_rect.min.y + (i + 1) as f32 * step_h + 0.5),
        );
        let cr = if i == 0 {
            CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 }
        } else if i + 1 == steps {
            CornerRadius { nw: 0, ne: 0, sw: 8, se: 8 }
        } else {
            CornerRadius::ZERO
        };
        painter.rect_filled(seg, cr, hsv_to_rgb(h, s, tv.max(0.05)));
    }
    painter.rect_stroke(bar_rect, 8.0, Stroke::new(1.0_f32, border_col), egui::StrokeKind::Inside);

    let bar_y = bar_rect.min.y + (1.0 - v) * bar_rect.height();
    let bar_thumb = Rect::from_center_size(Pos2::new(bar_rect.center().x, bar_y), Vec2::new(bar_w + 6.0, 7.0));
    painter.rect_filled(bar_thumb, 3.5, Color32::WHITE);
    painter.rect_stroke(bar_thumb, 3.5, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 100)), egui::StrokeKind::Inside);

    if changed {
        Some(color_to_hex(hsv_to_rgb(h, s, v)))
    } else {
        None
    }
}

/// Interactive RGB channel sliders (0-255) + editable `#RRGGBB` Hex field.
/// Returns `Some("#RRGGBB")` when any value changes.
pub fn show_rgb_hex_editor(
    ui: &mut egui::Ui,
    id_salt: &str,
    current: Color32,
    p: crate::theme::Palette,
) -> Option<String> {
    let mut r = current.r();
    let mut g = current.g();
    let mut b = current.b();
    let mut changed = false;

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 5.0;
        for (lbl, val, tint) in [
            ("R", &mut r, Color32::from_rgb(0xE0, 0x3E, 0x3E)),
            ("G", &mut g, Color32::from_rgb(0x22, 0x9A, 0x5B)),
            ("B", &mut b, Color32::from_rgb(0x25, 0x63, 0xEB)),
        ] {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(lbl).strong().size(11.5).color(tint));
                let mut vf = *val as f32;
                ui.style_mut().spacing.slider_width = 128.0;
                if ui
                    .add(egui::Slider::new(&mut vf, 0.0..=255.0).step_by(1.0).show_value(false))
                    .changed()
                {
                    *val = vf.round().clamp(0.0, 255.0) as u8;
                    changed = true;
                }
                if ui
                    .add(egui::DragValue::new(val).range(0..=255).speed(1.0))
                    .changed()
                {
                    changed = true;
                }
            });
        }
        // Hex text input synced with live color
        let hex_id = ui.id().with((id_salt, "hex_buf"));
        let mut hex_buf: String = ui
            .ctx()
            .data(|d| d.get_temp(hex_id))
            .unwrap_or_else(|| color_to_hex(current));
        if !changed && !ui.ctx().wants_keyboard_input() {
            hex_buf = color_to_hex(current);
        }
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("HEX").size(11.0).color(p.ink_muted));
            let resp = ui.add_sized(
                [84.0, 24.0],
                egui::TextEdit::singleline(&mut hex_buf).font(egui::FontId::monospace(11.5)),
            );
            if resp.changed() {
                if let Some([rr, gg, bb]) = crate::theme::parse_hex_rgb(&hex_buf) {
                    r = rr;
                    g = gg;
                    b = bb;
                    changed = true;
                }
            }
            ui.ctx().data_mut(|d| d.insert_temp(hex_id, hex_buf));
        });
    });

    if changed {
        Some(color_to_hex(Color32::from_rgb(r, g, b)))
    } else {
        None
    }
}
