//! Native macOS / Apple-grade widget kit for Vane Settings & popovers.
//! Replaces generic grey immediate-mode buttons with crisp, balanced surfaces,
//! proper hover states, and contrast-guarded primary actions.

use crate::motion;
use crate::theme::{self, lerp_color};
use eframe::egui::{self, Color32, Response, Sense, Stroke, Ui, Vec2};

pub fn apple_button(ui: &mut Ui, ctx: &egui::Context, label: &str, p: theme::Palette) -> Response {
    let font = egui::FontId::proportional(crate::velements::VTypeScale::default().label);
    let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), p.ink).size().x;
    let size = Vec2::new((text_w + 28.0).max(64.0), 32.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ht = motion::snappy_hover_t(ctx, resp.id.with("ab_h"), resp.hovered());
    let fill = lerp_color(p.surface_elevated, p.surface_hover, ht);
    let border = lerp_color(p.border, p.accent.gamma_multiply(0.55), ht);
    ui.painter().rect_filled(rect, 8.0, fill);
    ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.0_f32, border), egui::StrokeKind::Inside);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        p.ink,
    );
    resp
}

pub fn apple_primary_button(
    ui: &mut Ui,
    ctx: &egui::Context,
    label: &str,
    p: theme::Palette,
) -> Response {
    let font = egui::FontId::proportional(crate::velements::VTypeScale::default().label);
    let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), p.accent_on).size().x;
    let size = Vec2::new((text_w + 28.0).max(72.0), 32.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ht = motion::snappy_hover_t(ctx, resp.id.with("apb_h"), resp.hovered());
    let fill = lerp_color(p.accent, Color32::WHITE, ht * 0.14);
    ui.painter().rect_filled(rect, 8.0, fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        p.accent_on,
    );
    resp
}

pub fn apple_segmented(
    ui: &mut Ui,
    ctx: &egui::Context,
    id: egui::Id,
    options: &[&str],
    current: usize,
    p: theme::Palette,
) -> Option<usize> {
    let dark = ui.visuals().dark_mode;
    let track_bg = if dark {
        Color32::from_rgb(0x20, 0x20, 0x23)
    } else {
        Color32::from_rgb(0xE8, 0xE8, 0xED)
    };
    let thumb_bg = if dark {
        Color32::from_rgb(0x46, 0x46, 0x4B)
    } else {
        Color32::WHITE
    };
    let font = egui::FontId::proportional(crate::velements::VTypeScale::default().label);
    let mut widths = Vec::with_capacity(options.len());
    let mut total_w = 8.0_f32;
    for &opt in options {
        let w = (ui.painter().layout_no_wrap(opt.to_string(), font.clone(), p.ink).size().x + 24.0).max(48.0);
        widths.push(w);
        total_w += w;
    }
    let (track_r, _) = ui.allocate_exact_size(Vec2::new(total_w, 32.0), Sense::hover());
    ui.painter().rect_filled(track_r, 8.0, track_bg);

    let mut picked = None;
    let mut x = track_r.min.x + 4.0;
    for (i, &opt) in options.iter().enumerate() {
        let sr = egui::Rect::from_min_size(egui::pos2(x, track_r.min.y + 4.0), Vec2::new(widths[i], 24.0));
        let sresp = ui.interact(sr, id.with(("seg", i)), Sense::click());
        if sresp.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let is_cur = i == current;
        if is_cur {
            ui.painter().rect_filled(sr, 6.0, thumb_bg);
            ui.painter().rect_stroke(
                sr,
                6.0,
                Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(0, 0, 0, if dark { 70 } else { 22 })),
                egui::StrokeKind::Inside,
            );
        } else if sresp.hovered() {
            ui.painter().rect_filled(
                sr,
                6.0,
                Color32::from_rgba_unmultiplied(128, 128, 140, 26),
            );
        }
        ui.painter().text(
            sr.center(),
            egui::Align2::CENTER_CENTER,
            opt,
            font.clone(),
            if is_cur { p.ink } else { p.ink_muted },
        );
        if sresp.clicked() && !is_cur {
            picked = Some(i);
        }
        x += widths[i];
    }
    picked
}

/// Clean uppercase section label for grouping rows inside Settings sidebar.
pub fn settings_group_header(ui: &mut Ui, label: &str, p: theme::Palette) {
    ui.add_space(crate::velements::GRID_2);
    ui.horizontal(|ui| {
        ui.add_space(crate::velements::GRID_3);
        ui.label(
            egui::RichText::new(label)
                .size(crate::velements::VTypeScale::default().caption)
                .strong()
                .color(p.ink_muted.gamma_multiply(0.9)),
        );
    });
    ui.add_space(crate::velements::GRID_1);
}

/// Clean macOS System Settings sidebar row with colorful rounded-square squircle
/// vector icon badge and Vane accent active selection pill.
pub fn apple_sidebar_row(
    ui: &mut Ui,
    ctx: &egui::Context,
    icon_bg: Color32,
    label: &str,
    icon: crate::icons::SettingsIcon,
    active: bool,
    p: theme::Palette,
) -> Response {
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 31.0), Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ht = motion::snappy_hover_t(ctx, resp.id.with("asr_h"), resp.hovered());
    if active {
        ui.painter().rect_filled(r, 8.5, p.accent);
    } else if ht > 0.01 {
        ui.painter().rect_filled(
            r,
            8.5,
            lerp_color(Color32::TRANSPARENT, p.surface_hover, ht),
        );
    }
    let badge_r = egui::Rect::from_center_size(egui::pos2(r.min.x + 17.0, r.center().y), Vec2::splat(21.0));
    ui.painter().rect_filled(
        badge_r,
        6.0,
        if active {
            Color32::from_rgba_unmultiplied(255, 255, 255, 52)
        } else {
            icon_bg
        },
    );
    crate::icons::draw_settings_icon(ui.painter(), badge_r.center(), icon, Color32::WHITE);
    ui.painter().text(
        egui::pos2(r.min.x + 35.0, r.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(12.4),
        if active { p.accent_on } else { p.ink },
    );
    resp
}

/// Crisp Apple-grade custom horizontal slider (rounded track, accent fill, white thumb).
pub fn apple_slider(
    ui: &mut Ui,
    ctx: &egui::Context,
    id: egui::Id,
    val: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    width: f32,
    p: theme::Palette,
) -> bool {
    let w = width.max(72.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 20.0), Sense::click_and_drag());
    if resp.hovered() || resp.dragged() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(0.0001);
    let mut changed = false;
    if (resp.clicked() || resp.dragged()) && resp.interact_pointer_pos().is_some() {
        let px = resp.interact_pointer_pos().unwrap().x;
        let t = ((px - (rect.min.x + 7.0)) / (rect.width() - 14.0).max(1.0)).clamp(0.0, 1.0);
        let next = min + t * span;
        if (next - *val).abs() > 0.001 {
            *val = next;
            changed = true;
        }
    }
    let t = ((*val - min) / span).clamp(0.0, 1.0);
    let track_r = egui::Rect::from_center_size(rect.center(), Vec2::new(w - 6.0, 5.0));
    ui.painter().rect_filled(track_r, 2.5, p.border);
    let fill_w = (track_r.width() * t).max(0.0);
    if fill_w > 1.0 {
        let fill_r = egui::Rect::from_min_size(track_r.min, Vec2::new(fill_w, 5.0));
        ui.painter().rect_filled(fill_r, 2.5, p.accent);
    }
    let thumb_x = rect.min.x + 7.0 + t * (rect.width() - 14.0);
    let hov = crate::motion::snappy_hover_t(ctx, id, resp.hovered() || resp.dragged());
    let thumb_rad = 6.5 + hov * 1.2;
    let tc = egui::pos2(thumb_x, rect.center().y);
    ui.painter().circle_filled(tc + egui::vec2(0.0, 1.0), thumb_rad + 0.4, Color32::from_rgba_unmultiplied(0, 0, 0, 38));
    ui.painter().circle_filled(tc, thumb_rad, Color32::WHITE);
    ui.painter().circle_stroke(tc, thumb_rad, Stroke::new(1.0_f32, p.border));
    changed
}

/// Original Vane accent-driven pill button with subtle top specular highlight.
pub fn vane_accent_pill_button(
    ui: &mut Ui,
    ctx: &egui::Context,
    label: &str,
    primary: bool,
    p: theme::Palette,
) -> Response {
    let font = egui::FontId::proportional(crate::velements::VTypeScale::default().label);
    let tw = ui.painter().layout_no_wrap(label.to_string(), font.clone(), p.ink).size().x;
    let size = Vec2::new((tw + 28.0).max(72.0), 32.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ht = motion::snappy_hover_t(ctx, resp.id.with("vap_h"), resp.hovered());
    if primary {
        let base = lerp_color(p.accent, Color32::WHITE, ht * 0.12);
        ui.painter().rect_filled(rect, 999.0, base);
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, font, p.accent_on);
    } else {
        let fill = lerp_color(p.accent_soft, p.accent.gamma_multiply(0.24), ht);
        let border = lerp_color(p.border, p.accent.gamma_multiply(0.75), ht);
        ui.painter().rect_filled(rect, 999.0, fill);
        ui.painter().rect_stroke(rect, 999.0, Stroke::new(1.0_f32, border), egui::StrokeKind::Inside);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            font,
            lerp_color(p.ink, p.accent, ht * 0.8),
        );
    }
    resp
}

/// Compact accent-tinted chip button replacing plain egui `small_button` in floating pills.
pub fn vane_chip_button(
    ui: &mut Ui,
    ctx: &egui::Context,
    label: &str,
    selected: bool,
    p: theme::Palette,
) -> Response {
    let font = egui::FontId::proportional(11.5);
    let tw = ui.painter().layout_no_wrap(label.to_string(), font.clone(), p.ink).size().x;
    let size = Vec2::new((tw + 24.0).max(32.0), 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ht = motion::snappy_hover_t(ctx, resp.id.with("vcb_h"), resp.hovered());
    let fill = if selected {
        lerp_color(p.accent, Color32::WHITE, ht * 0.12)
    } else {
        lerp_color(p.surface, p.accent_soft, ht)
    };
    let border = if selected {
        p.accent
    } else {
        lerp_color(p.border, p.accent.gamma_multiply(0.7), ht)
    };
    let fg = if selected {
        p.accent_on
    } else {
        lerp_color(p.ink, p.accent, ht * 0.7)
    };
    ui.painter().rect_filled(rect, 999.0, fill);
    ui.painter().rect_stroke(rect, 999.0, Stroke::new(1.0_f32, border), egui::StrokeKind::Inside);
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, font, fg);
    resp
}

/// Original Vane collapsed-rail pill button with accent specular active state.
pub fn vane_rail_pill_button(
    ui: &mut Ui,
    ctx: &egui::Context,
    id: egui::Id,
    size: f32,
    active: bool,
    p: theme::Palette,
) -> (egui::Rect, Response, Color32) {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ht = motion::snappy_hover_t(ctx, id, resp.hovered());
    let radius = (size * 0.34).round();
    let fill = if active {
        lerp_color(p.accent, Color32::WHITE, ht * 0.12)
    } else {
        lerp_color(p.surface, p.accent_soft, ht)
    };
    let border = if active {
        Color32::from_rgba_unmultiplied(255, 255, 255, 72)
    } else {
        lerp_color(p.border, p.accent.gamma_multiply(0.78), ht)
    };
    ui.painter().rect_filled(rect, radius, fill);
    ui.painter().rect_stroke(rect, radius, Stroke::new(1.0_f32, border), egui::StrokeKind::Inside);
    let icon_col = if active {
        p.accent_on
    } else {
        lerp_color(p.ink_muted, p.accent, ht)
    };
    (rect, resp, icon_col)
}

/// Calibrated rounded pill text input with centered vertical alignment & accent focus ring.
#[allow(clippy::too_many_arguments)]
pub fn apple_text_input(
    ui: &mut Ui,
    _ctx: &egui::Context,
    id: egui::Id,
    text: &mut String,
    hint: &str,
    width: f32,
    height: f32,
    p: theme::Palette,
) -> Response {
    let w = width.max(80.0);
    let h = height.max(28.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let has_focus = ui.memory(|m| m.has_focus(id));
    ui.painter().rect_filled(rect, h * 0.5, p.surface_elevated);
    ui.painter().rect_stroke(
        rect,
        h * 0.5,
        Stroke::new(
            if has_focus { 1.4_f32 } else { 1.0_f32 },
            if has_focus { p.accent } else { p.border },
        ),
        egui::StrokeKind::Inside,
    );
    let inner = egui::Rect::from_min_max(
        egui::pos2(rect.min.x + 12.0, rect.min.y + 4.0),
        egui::pos2(rect.max.x - 12.0, rect.max.y - 4.0),
    );
    ui.put(
        inner,
        egui::TextEdit::singleline(text)
            .id(id)
            .frame(false)
            .vertical_align(egui::Align::Center)
            .hint_text(hint)
            .text_color(p.ink),
    )
}

/// Compact pill button paired with a vector acoustic mode icon for Vane Acoustics.
pub fn audio_mode_chip(
    ui: &mut Ui,
    ctx: &egui::Context,
    mode: vane_core::AudioSpatialMode,
    selected: bool,
    compact: bool,
    p: theme::Palette,
) -> Response {
    let label = if compact { mode.short_label() } else { mode.label() };
    let font = egui::FontId::proportional(if compact { 11.0 } else { 12.0 });
    let tw = ui.painter().layout_no_wrap(label.to_string(), font.clone(), p.ink).size().x;
    let h = if compact { 28.0 } else { 32.0 };
    let size = Vec2::new((tw + 40.0).max(64.0), h);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ht = motion::snappy_hover_t(ctx, resp.id.with("amc_h"), resp.hovered());
    let fill = if selected {
        lerp_color(p.accent, Color32::WHITE, ht * 0.12)
    } else {
        lerp_color(p.surface, p.accent_soft, ht)
    };
    let border = if selected {
        p.accent
    } else {
        lerp_color(p.border, p.accent.gamma_multiply(0.65), ht)
    };
    let fg = if selected { p.accent_on } else { p.ink };
    let ic = if selected { p.accent_on } else { lerp_color(p.ink_muted, p.accent, ht) };
    ui.painter().rect_filled(rect, 999.0, fill);
    ui.painter().rect_stroke(rect, 999.0, Stroke::new(1.0_f32, border), egui::StrokeKind::Inside);
    crate::icons::draw_audio_mode_icon(
        ui.painter(),
        egui::pos2(rect.min.x + 15.0, rect.center().y),
        mode,
        ic,
    );
    ui.painter().text(
        egui::pos2(rect.min.x + 27.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        font,
        fg,
    );
    resp
}
