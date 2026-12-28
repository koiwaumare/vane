//! Native Vane widget kit for Settings & popovers.
//! Replaces generic grey immediate-mode buttons with crisp, balanced surfaces,
//! proper hover states, and contrast-guarded primary actions.

use crate::motion;
use crate::theme::{self, lerp_color};
use eframe::egui::{self, Color32, Response, Sense, Stroke, Ui, Vec2};

pub fn vane_button(ui: &mut Ui, ctx: &egui::Context, label: &str, p: theme::Palette) -> Response {
    let font = egui::FontId::proportional(crate::velements::VTypeScale::default().label);
    let text_w = ui.painter().layout_no_wrap(label.to_string(), font.clone(), p.ink).size().x;
    let size = Vec2::new((text_w + 28.0).max(64.0), 32.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ht = motion::snappy_hover_t(ctx, resp.id.with("ab_h"), resp.hovered());
    theme::paint_material_surface(ui.painter(), rect, 8.0, p, false, ht, resp.is_pointer_button_down_on());
    theme::paint_press_wave(ui.painter(), ctx, resp.id, rect, 8.0, &resp, p);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        p.ink,
    );
    resp
}

pub fn vane_primary_button(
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
    theme::paint_material_surface(ui.painter(), rect, 8.0, p, true, ht, resp.is_pointer_button_down_on());
    theme::paint_press_wave(ui.painter(), ctx, resp.id, rect, 8.0, &resp, p);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font,
        p.accent_on,
    );
    resp
}

pub fn vane_segmented(
    ui: &mut Ui,
    ctx: &egui::Context,
    id: egui::Id,
    options: &[&str],
    current: usize,
    p: theme::Palette,
) -> Option<usize> {
    let track_r_val = match p.button_material {
        vane_core::ButtonMaterialStyle::MaterialYou => 999.0_f32,
        vane_core::ButtonMaterialStyle::WindowsMica
        | vane_core::ButtonMaterialStyle::WindowsFluent => 6.0_f32,
        vane_core::ButtonMaterialStyle::LiquidGlass => 10.0_f32,
        vane_core::ButtonMaterialStyle::OpaqueMatte => 8.0_f32,
    };
    let thumb_r_val = match p.button_material {
        vane_core::ButtonMaterialStyle::MaterialYou => 999.0_f32,
        vane_core::ButtonMaterialStyle::WindowsMica
        | vane_core::ButtonMaterialStyle::WindowsFluent => 4.0_f32,
        vane_core::ButtonMaterialStyle::LiquidGlass => 8.0_f32,
        vane_core::ButtonMaterialStyle::OpaqueMatte => 6.0_f32,
    };
    let track_bg = if p.button_material == vane_core::ButtonMaterialStyle::MaterialYou {
        lerp_color(p.surface, p.accent, if p.is_dark() { 0.14 } else { 0.08 })
    } else {
        p.surface
    };
    let hover_bg = p.surface_hover;
    let font = egui::FontId::proportional(crate::velements::VTypeScale::default().label);
    let mut widths = Vec::with_capacity(options.len());
    let mut total_w = 8.0_f32;
    for &opt in options {
        let w = (ui.painter().layout_no_wrap(opt.to_string(), font.clone(), p.ink).size().x + 24.0).max(48.0);
        widths.push(w);
        total_w += w;
    }
    let (track_r, _) = ui.allocate_exact_size(Vec2::new(total_w, 32.0), Sense::hover());
    ui.painter().rect_filled(track_r, track_r_val, track_bg);
    if p.button_material != vane_core::ButtonMaterialStyle::MaterialYou {
        ui.painter().rect_stroke(track_r, track_r_val, Stroke::new(1.0_f32, p.hairline), egui::StrokeKind::Inside);
    }

    let mut picked = None;
    let mut x = track_r.min.x + 4.0;
    for (i, &opt) in options.iter().enumerate() {
        let sr = egui::Rect::from_min_size(egui::pos2(x, track_r.min.y + 4.0), Vec2::new(widths[i], 24.0));
        let sresp = ui.interact(sr, id.with(("seg", i)), Sense::click());
        if sresp.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let is_cur = i == current;
        let ht = motion::snappy_hover_t(ctx, id.with(("segh", i)), sresp.hovered());
        if is_cur {
            theme::paint_material_surface(ui.painter(), sr, thumb_r_val, p, p.button_material == vane_core::ButtonMaterialStyle::MaterialYou, ht, sresp.is_pointer_button_down_on());
            theme::paint_press_wave(ui.painter(), ctx, id.with(("segw", i)), sr, thumb_r_val, &sresp, p);
        } else if ht > 0.01 {
            ui.painter().rect_filled(sr, thumb_r_val, hover_bg.gamma_multiply(ht));
        }
        let fg = if is_cur {
            if p.button_material == vane_core::ButtonMaterialStyle::MaterialYou { p.accent_on } else { p.ink }
        } else {
            p.ink_muted
        };
        ui.painter().text(
            sr.center(),
            egui::Align2::CENTER_CENTER,
            opt,
            font.clone(),
            fg,
        );
        if sresp.clicked() && !is_cur {
            picked = Some(i);
        }
        x += widths[i];
    }
    picked
}

/// Clean Vane Settings sidebar row with switchable soft-tinted or vibrant
/// rounded-square squircle vector icon badge and Vane accent active selection pill.
pub fn vane_sidebar_row(
    ui: &mut Ui,
    ctx: &egui::Context,
    icon_bg: Color32,
    label: &str,
    icon: crate::icons::SettingsIcon,
    active: bool,
    soft_icons: bool,
    p: theme::Palette,
) -> Response {
    let w = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ht = motion::snappy_hover_t(ctx, resp.id.with("asr_h"), resp.hovered());
    if active {
        ui.painter().rect_filled(r, 8.0, p.accent);
    } else if ht > 0.01 {
        ui.painter().rect_filled(
            r,
            8.0,
            lerp_color(Color32::TRANSPARENT, p.surface_hover, ht),
        );
    }
    let badge_r = egui::Rect::from_center_size(egui::pos2(r.min.x + 15.0, r.center().y), Vec2::splat(20.0));
    let (badge_fill, icon_fg) = if active {
        (Color32::from_rgba_unmultiplied(255, 255, 255, 56), Color32::WHITE)
    } else if soft_icons {
        (icon_bg.gamma_multiply(0.15), icon_bg)
    } else {
        (icon_bg, Color32::WHITE)
    };
    ui.painter().rect_filled(badge_r, 6.0, badge_fill);
    crate::icons::draw_settings_icon(ui.painter(), badge_r.center(), icon, icon_fg);
    ui.painter().text(
        egui::pos2(r.min.x + 34.0, r.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        egui::FontId::proportional(crate::velements::VTypeScale::default().label),
        if active { p.accent_on } else { p.ink },
    );
    resp
}

/// Crisp Vane custom horizontal slider (rounded track, accent fill, white thumb).
pub fn vane_slider(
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
    theme::paint_material_surface(ui.painter(), rect, 999.0, p, primary, ht, resp.is_pointer_button_down_on());
    theme::paint_press_wave(ui.painter(), ctx, resp.id, rect, 999.0, &resp, p);
    if primary {
        ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, label, font, p.accent_on);
    } else {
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
    let font = egui::FontId::proportional(crate::velements::VTypeScale::default().label);
    let tw = ui.painter().layout_no_wrap(label.to_string(), font.clone(), p.ink).size().x;
    let size = Vec2::new((tw + 24.0).max(32.0), 28.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ht = motion::snappy_hover_t(ctx, resp.id.with("vcb_h"), resp.hovered());
    theme::paint_material_surface(ui.painter(), rect, 999.0, p, selected, ht, resp.is_pointer_button_down_on());
    theme::paint_press_wave(ui.painter(), ctx, resp.id, rect, 999.0, &resp, p);
    let fg = if selected {
        p.accent_on
    } else {
        lerp_color(p.ink, p.accent, ht * 0.7)
    };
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
    theme::paint_material_surface(ui.painter(), rect, radius, p, active, ht, resp.is_pointer_button_down_on());
    theme::paint_press_wave(ui.painter(), ctx, id, rect, radius, &resp, p);
    let icon_col = if active {
        p.accent_on
    } else {
        lerp_color(p.ink_muted, p.accent, ht)
    };
    (rect, resp, icon_col)
}

/// Calibrated field input matching Settings buttons and active `ButtonMaterialStyle`.
#[allow(clippy::too_many_arguments)]
pub fn vane_field_input(
    ui: &mut Ui,
    _ctx: &egui::Context,
    id: egui::Id,
    text: &mut String,
    hint: &str,
    width: f32,
    height: f32,
    password: bool,
    p: theme::Palette,
) -> Response {
    let w = width.max(72.0);
    let h = height.max(28.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let has_focus = ui.memory(|m| m.has_focus(id));
    let dark = ui.visuals().dark_mode;
    let r = match p.button_material {
        vane_core::ButtonMaterialStyle::MaterialYou => h * 0.5,
        vane_core::ButtonMaterialStyle::WindowsMica
        | vane_core::ButtonMaterialStyle::WindowsFluent => 6.0,
        vane_core::ButtonMaterialStyle::LiquidGlass => 10.0,
        vane_core::ButtonMaterialStyle::OpaqueMatte => crate::velements::VRadius::default().md,
    };
    let fill = match p.button_material {
        vane_core::ButtonMaterialStyle::MaterialYou => {
            lerp_color(if dark { p.surface } else { p.canvas }, p.accent, if dark { 0.14 } else { 0.06 })
        }
        vane_core::ButtonMaterialStyle::LiquidGlass => {
            if dark { lerp_color(p.surface, Color32::from_rgb(0x2F, 0x36, 0x45), 0.30) } else { Color32::WHITE }
        }
        _ => if dark { p.surface } else { p.canvas },
    };
    ui.painter().rect_filled(rect, r, fill);
    if p.button_material == vane_core::ButtonMaterialStyle::LiquidGlass {
        let inset_h = (r * 0.6).clamp(4.0, 14.0);
        ui.painter().line_segment(
            [egui::pos2(rect.min.x + inset_h, rect.min.y + 1.0), egui::pos2(rect.max.x - inset_h, rect.min.y + 1.0)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, if dark { 64 } else { 220 })),
        );
    }
    let stroke_col = if has_focus {
        p.accent
    } else if p.button_material == vane_core::ButtonMaterialStyle::MaterialYou {
        Color32::TRANSPARENT
    } else {
        p.border
    };
    if stroke_col != Color32::TRANSPARENT {
        ui.painter().rect_stroke(
            rect,
            r,
            Stroke::new(if has_focus { 1.5_f32 } else { 1.0_f32 }, stroke_col),
            egui::StrokeKind::Inside,
        );
    }
    if p.button_material == vane_core::ButtonMaterialStyle::WindowsFluent && has_focus {
        ui.painter().line_segment(
            [egui::pos2(rect.min.x + 6.0, rect.max.y - 1.0), egui::pos2(rect.max.x - 6.0, rect.max.y - 1.0)],
            Stroke::new(2.0_f32, p.accent),
        );
    }
    let inner = egui::Rect::from_min_max(
        egui::pos2(rect.min.x + 12.0, rect.min.y + 4.0),
        egui::pos2(rect.max.x - 12.0, rect.max.y - 4.0),
    );
    ui.put(
        inner,
        egui::TextEdit::singleline(text)
            .id(id)
            .password(password)
            .frame(false)
            .font(egui::FontId::proportional(crate::velements::VTypeScale::default().label))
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
    theme::paint_material_surface(ui.painter(), rect, 999.0, p, selected, ht, resp.is_pointer_button_down_on());
    theme::paint_press_wave(ui.painter(), ctx, resp.id, rect, 999.0, &resp, p);
    let fg = if selected { p.accent_on } else { p.ink };
    let ic = if selected { p.accent_on } else { lerp_color(p.ink_muted, p.accent, ht) };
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
