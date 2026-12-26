use eframe::egui;

/// Decelerating cubic curve for entrances (0 -> 1).
pub fn ease_out_cubic(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    1.0 - (1.0 - u).powi(3)
}

/// Accelerating cubic curve for exits (0 -> 1).
pub fn ease_in_cubic(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    u * u * u
}

/// Subtle playful overshoot curve (around 8% overshoot) for tactile pops.
pub fn ease_out_back(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    let c1 = 1.15_f32;
    let c3 = c1 + 1.0;
    1.0 + c3 * (u - 1.0).powi(3) + c1 * (u - 1.0).powi(2)
}

/// Smooth on-screen transition curve.
#[allow(dead_code)]
pub fn ease_in_out_cubic(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    if u < 0.5 {
        4.0 * u * u * u
    } else {
        1.0 - (-2.0 * u + 2.0).powi(3) * 0.5
    }
}

/// Smooth C1-continuous hover transition without reversal flicker (120ms).
pub fn hover_t(ctx: &egui::Context, id: egui::Id, active: bool) -> f32 {
    let raw = ctx.animate_bool_with_time(id, active, 0.12);
    let u = raw.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Crisp C1-continuous button/toolbar hover transition (100ms).
pub fn snappy_hover_t(ctx: &egui::Context, id: egui::Id, active: bool) -> f32 {
    let raw = ctx.animate_bool_with_time(id, active, 0.10);
    let u = raw.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Directional popover/reveal transition: 190ms ease-out entrance, 140ms ease-in exit.
pub fn pop_t(ctx: &egui::Context, id: egui::Id, open: bool) -> f32 {
    let dur = if open { 0.19 } else { 0.14 };
    let raw = ctx.animate_bool_with_time(id, open, dur);
    if open {
        ease_out_cubic(raw)
    } else {
        1.0 - ease_in_cubic(1.0 - raw)
    }
}

/// Smooth popover/rail reveal transition (140ms C1-continuous).
pub fn snappy_pop_t(ctx: &egui::Context, id: egui::Id, open: bool) -> f32 {
    let raw = ctx.animate_bool_with_time(id, open, 0.14);
    let u = raw.clamp(0.0, 1.0);
    u * u * (3.0 - 2.0 * u)
}

/// Playful spring-back micro-bounce: 200ms ease-out-back enter, 140ms ease-in exit.
pub fn spring_back_t(ctx: &egui::Context, id: egui::Id, active: bool) -> f32 {
    let dur = if active { 0.20 } else { 0.14 };
    let raw = ctx.animate_bool_with_time(id, active, dur);
    if active {
        ease_out_back(raw)
    } else {
        1.0 - ease_in_cubic(1.0 - raw)
    }
}

/// Mature quintic deceleration curve for crisp macOS/iOS transitions (zero bounce).
#[allow(dead_code)]
pub fn ease_out_quint(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    1.0 - (1.0 - u).powi(5)
}

/// Fast-start exponential settle curve for slide-in panels and toast entrances.
pub fn ease_out_expo(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    if u >= 1.0 {
        1.0
    } else {
        1.0 - 2.0_f32.powf(-10.0 * u)
    }
}

/// Smooth critically-damped boolean transition for settings sections and expandable toasts.
pub fn spring_t(ctx: &egui::Context, id: egui::Id, target: bool, secs: f32) -> f32 {
    let raw = ctx.animate_bool_with_time(id, target, secs.max(0.06));
    if target {
        ease_out_expo(raw)
    } else {
        1.0 - ease_in_cubic(1.0 - raw)
    }
}

/// Smooth continuous interpolation for progress rings, bars, and meters.
pub fn smooth_value(ctx: &egui::Context, id: egui::Id, target: f32, secs: f32) -> f32 {
    ctx.animate_value_with_time(id, target, secs.max(0.04))
}
