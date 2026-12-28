//! `vMotion` — Critically damped harmonic spring animation engine for Vane.
//!
//! Replaces rigid timer-based easing with velocity-preserving spring physics
//! so mid-flight hover/collapse/popover reversals glide smoothly with zero
//! snapping, zero flicker, and minimal idle CPU usage.

use eframe::egui;
use std::sync::atomic::{AtomicBool, Ordering};

static REDUCE_MOTION: AtomicBool = AtomicBool::new(false);

/// Enables or disables reduced-motion mode globally (snaps transitions instantly when true).
pub fn set_reduce_motion(reduced: bool) {
    REDUCE_MOTION.store(reduced, Ordering::Relaxed);
}

pub fn is_reduce_motion() -> bool {
    REDUCE_MOTION.load(Ordering::Relaxed)
}

/// Tuned harmonic spring presets (`stiffness`, `damping`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VMotionPreset {
    /// Crisp tactile feedback for buttons, hover pills, active indicators.
    Snappy,
    /// Fluid motion for sidebar collapse/expand, popovers, and panels.
    Fluid,
    /// Gentle organic micro-settle for toggles, toasts, and chips.
    Sweet,
    /// Silky damped inertia for meters, visualizers, and progress bars.
    Silky,
}

impl VMotionPreset {
    pub fn params(self) -> (f32, f32) {
        // Tightly critically damped springs (zero bounce, crisp ~60-100ms settle).
        match self {
            VMotionPreset::Snappy => (1600.0, 80.0),
            VMotionPreset::Fluid => (1225.0, 70.0),
            VMotionPreset::Sweet => (1024.0, 64.0),
            VMotionPreset::Silky => (784.0, 56.0),
        }
    }
}

/// Velocity-preserving harmonic spring state stored inside `egui::Context` memory.
#[derive(Debug, Clone, Copy)]
pub struct VMotionSpring {
    pub pos: f32,
    pub vel: f32,
}

impl VMotionSpring {
    pub fn new(initial: f32) -> Self {
        Self {
            pos: initial,
            vel: 0.0,
        }
    }

    /// Advances the spring toward `target` using 2 semi-implicit Euler substeps
    /// for guaranteed numerical stability even across frame drops.
    /// Returns `true` while the spring is still visibly in motion.
    pub fn step(&mut self, target: f32, dt: f32, preset: VMotionPreset) -> bool {
        let dt_clamped = dt.clamp(0.001, 0.033);
        let (k, d) = preset.params();
        let sub_dt = dt_clamped * 0.5;
        for _ in 0..2 {
            let force = (target - self.pos) * k - self.vel * d;
            self.vel += force * sub_dt;
            self.pos += self.vel * sub_dt;
        }
        let dist = (target - self.pos).abs();
        let speed = self.vel.abs();
        if dist < 0.008 && speed < 0.04 {
            self.pos = target;
            self.vel = 0.0;
            false
        } else {
            true
        }
    }
}

/// Drives a continuous `f32` value via a `vMotion` spring, preserving momentum
/// on mid-flight target changes and scheduling repaints only while moving.
pub fn spring_float(ctx: &egui::Context, id: egui::Id, target: f32, preset: VMotionPreset) -> f32 {
    if is_reduce_motion() {
        ctx.data_mut(|d| d.insert_temp(id, VMotionSpring::new(target)));
        return target;
    }
    let dt = ctx.input(|i| i.stable_dt).clamp(0.001, 0.033);
    let (val, moving) = ctx.data_mut(|d| {
        let mut s = d
            .get_temp::<VMotionSpring>(id)
            .unwrap_or_else(|| VMotionSpring::new(target));
        let active = s.step(target, dt, preset);
        d.insert_temp(id, s);
        (s.pos, active)
    });
    if moving {
        ctx.request_repaint();
    }
    val
}

/// Drives a boolean UI state (`false -> 0.0`, `true -> 1.0`) via a `vMotion` spring.
pub fn spring_bool(ctx: &egui::Context, id: egui::Id, active: bool, preset: VMotionPreset) -> f32 {
    spring_float(ctx, id, if active { 1.0 } else { 0.0 }, preset).clamp(0.0, 1.0)
}

/// Decelerating cubic curve for entrances (0 -> 1).
#[allow(dead_code)]
pub fn ease_out_cubic(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    1.0 - (1.0 - u).powi(3)
}

/// Accelerating cubic curve for exits (0 -> 1).
#[allow(dead_code)]
pub fn ease_in_cubic(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    u * u * u
}

/// Subtle playful overshoot curve (around 8% overshoot) for tactile pops.
#[allow(dead_code)]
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

/// Instant 0ms hover feedback (zero laggy fade trails or idle repaint churn).
pub fn hover_t(ctx: &egui::Context, id: egui::Id, active: bool) -> f32 {
    let val = if active { 1.0 } else { 0.0 };
    ctx.data_mut(|d| d.insert_temp(id, VMotionSpring::new(val)));
    val
}

/// Instant 0ms button/toolbar hover feedback (zero laggy fade trails).
pub fn snappy_hover_t(ctx: &egui::Context, id: egui::Id, active: bool) -> f32 {
    let val = if active { 1.0 } else { 0.0 };
    ctx.data_mut(|d| d.insert_temp(id, VMotionSpring::new(val)));
    val
}

/// Directional popover/reveal transition powered by `vMotion` (`Fluid`).
pub fn pop_t(ctx: &egui::Context, id: egui::Id, open: bool) -> f32 {
    spring_bool(ctx, id, open, VMotionPreset::Fluid)
}

/// Smooth popover/rail reveal transition powered by `vMotion` (`Snappy`).
#[allow(dead_code)]
pub fn snappy_pop_t(ctx: &egui::Context, id: egui::Id, open: bool) -> f32 {
    spring_bool(ctx, id, open, VMotionPreset::Snappy)
}

/// Tactile spring-back micro-bounce powered by `vMotion` (`Sweet`).
pub fn spring_back_t(ctx: &egui::Context, id: egui::Id, active: bool) -> f32 {
    spring_float(ctx, id, if active { 1.0 } else { 0.0 }, VMotionPreset::Sweet)
}

/// Mature quintic deceleration curve for crisp native desktop transitions (zero bounce).
#[allow(dead_code)]
pub fn ease_out_quint(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    1.0 - (1.0 - u).powi(5)
}

/// Fast-start exponential settle curve for slide-in panels and toast entrances.
#[allow(dead_code)]
pub fn ease_out_expo(t: f32) -> f32 {
    let u = t.clamp(0.0, 1.0);
    if u >= 1.0 {
        1.0
    } else {
        1.0 - 2.0_f32.powf(-10.0 * u)
    }
}

/// Smooth harmonic transition for settings sections and expandable toasts.
pub fn spring_t(ctx: &egui::Context, id: egui::Id, target: bool, secs: f32) -> f32 {
    let preset = if secs <= 0.14 {
        VMotionPreset::Snappy
    } else if secs <= 0.22 {
        VMotionPreset::Fluid
    } else {
        VMotionPreset::Sweet
    };
    spring_bool(ctx, id, target, preset)
}

/// Smooth continuous interpolation powered by `vMotion` (`Silky`).
pub fn smooth_value(ctx: &egui::Context, id: egui::Id, target: f32, secs: f32) -> f32 {
    let preset = if secs <= 0.08 {
        VMotionPreset::Snappy
    } else {
        VMotionPreset::Silky
    };
    spring_float(ctx, id, target, preset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_vmotion_presets_converge_to_targets() {
        for preset in [
            VMotionPreset::Snappy,
            VMotionPreset::Fluid,
            VMotionPreset::Sweet,
            VMotionPreset::Silky,
        ] {
            let mut s = VMotionSpring::new(0.0);
            for _ in 0..180 {
                let _ = s.step(1.0, 1.0 / 60.0, preset);
            }
            assert!((s.pos - 1.0).abs() < 0.005, "{preset:?} pos={}", s.pos);
            assert!(s.vel.abs() < 0.01, "{preset:?} vel={}", s.vel);

            for _ in 0..180 {
                let _ = s.step(0.0, 1.0 / 60.0, preset);
            }
            assert!(s.pos.abs() < 0.005, "{preset:?} back pos={}", s.pos);
        }
    }

    #[test]
    fn mid_flight_reversal_preserves_momentum() {
        let mut s = VMotionSpring::new(0.0);
        for _ in 0..2 {
            let _ = s.step(1.0, 1.0 / 60.0, VMotionPreset::Fluid);
        }
        assert!(s.pos > 0.1 && s.pos < 0.9);
        let prev_vel = s.vel;
        assert!(prev_vel > 0.0);
        let _ = s.step(0.0, 1.0 / 60.0, VMotionPreset::Fluid);
        // Should decelerate smoothly instead of snapping position straight to 0
        assert!(s.pos > 0.05);
        assert!(s.vel < prev_vel);
    }

    #[test]
    fn reduce_motion_snaps_without_oscillation() {
        let prev = is_reduce_motion();
        set_reduce_motion(true);
        let ctx = egui::Context::default();
        let val = spring_float(&ctx, egui::Id::new("rm_test"), 1.0, VMotionPreset::Sweet);
        assert!((val - 1.0).abs() < f32::EPSILON);
        let val2 = spring_float(&ctx, egui::Id::new("rm_test"), 0.0, VMotionPreset::Fluid);
        assert!(val2.abs() < f32::EPSILON);
        set_reduce_motion(prev);
    }
}
