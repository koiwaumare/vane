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
    /// Critically damped (~235 ms) silky entrance for floating search capsules.
    Glide,
    /// Crisp critically damped (~165 ms) exit for floating search capsules.
    Dismiss,
}

impl VMotionPreset {
    pub fn params(self) -> (f32, f32) {
        // Tightly critically damped springs (zero bounce, silky settle).
        match self {
            VMotionPreset::Snappy => (1600.0, 80.0),
            VMotionPreset::Fluid => (1225.0, 70.0),
            VMotionPreset::Sweet => (1024.0, 64.0),
            VMotionPreset::Silky => (784.0, 56.0),
            VMotionPreset::Glide => (360.0, 38.0),
            VMotionPreset::Dismiss => (625.0, 50.0),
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
        ctx.request_repaint_after(std::time::Duration::from_millis(8));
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

/// Frame-0-gated critically damped reveal controller for floating search capsules.
///
/// Prevents Win32 HWND/WGL creation latency from eating the first 40–60 ms of the entrance
/// animation by holding `t = 0.0` until after Frame 0 presents, then advancing with clamped `dt`.
#[derive(Debug, Clone)]
pub struct PopupRevealMotion {
    mounted: bool,
    present_frames: u8,
    spring: VMotionSpring,
    sheet_spring: VMotionSpring,
    sheet_height_spring: VMotionSpring,
    last_frame: Option<std::time::Instant>,
}

impl Default for PopupRevealMotion {
    fn default() -> Self {
        Self {
            mounted: false,
            present_frames: 0,
            spring: VMotionSpring::new(0.0),
            sheet_spring: VMotionSpring::new(0.0),
            sheet_height_spring: VMotionSpring::new(0.0),
            last_frame: None,
        }
    }
}

impl PopupRevealMotion {
    pub fn reset(&mut self) {
        self.mounted = false;
        self.present_frames = 0;
        self.spring = VMotionSpring::new(0.0);
        self.sheet_spring = VMotionSpring::new(0.0);
        self.sheet_height_spring = VMotionSpring::new(0.0);
        self.last_frame = None;
    }

    pub fn is_mounted(&self) -> bool {
        self.mounted
    }

    pub fn is_priming(&self) -> bool {
        self.mounted && self.present_frames <= 1
    }

    pub fn step_open(
        &mut self,
        open: bool,
        target_sheet_open: bool,
        target_sheet_h: f32,
        now: std::time::Instant,
    ) -> bool {
        let tgt_h = target_sheet_h.max(0.0);
        if is_reduce_motion() {
            self.mounted = open;
            self.present_frames = if open { 2 } else { 0 };
            self.spring = VMotionSpring::new(if open { 1.0 } else { 0.0 });
            self.sheet_spring = VMotionSpring::new(if open && target_sheet_open {
                1.0
            } else {
                0.0
            });
            self.sheet_height_spring = VMotionSpring::new(tgt_h);
            self.last_frame = None;
            return false;
        }
        if !open && !self.mounted {
            return false;
        }
        if open && !self.mounted {
            self.mounted = true;
            self.present_frames = 0;
            self.spring = VMotionSpring::new(0.0);
            self.sheet_spring = VMotionSpring::new(0.0);
            self.sheet_height_spring = VMotionSpring::new(tgt_h);
            self.last_frame = None;
            return true;
        }
        if self.present_frames == 0 {
            self.spring.pos = 0.0;
            self.spring.vel = 0.0;
            self.sheet_spring.pos = 0.0;
            self.sheet_spring.vel = 0.0;
            self.sheet_height_spring = VMotionSpring::new(tgt_h);
            self.present_frames = 1;
            self.last_frame = None;
            return true;
        }
        let dt = if self.present_frames == 1 {
            self.present_frames = 2;
            self.last_frame = Some(now);
            0.012_f32
        } else {
            let elapsed = self
                .last_frame
                .map(|prev| now.duration_since(prev).as_secs_f32())
                .unwrap_or(0.016);
            self.last_frame = Some(now);
            elapsed.clamp(0.004, 0.020)
        };

        let moving_main = self.spring.step(
            if open { 1.0 } else { 0.0 },
            dt,
            if open {
                VMotionPreset::Glide
            } else {
                VMotionPreset::Dismiss
            },
        );
        let sheet_target = if open && target_sheet_open { 1.0 } else { 0.0 };
        let moving_sheet = self.sheet_spring.step(
            sheet_target,
            dt,
            if target_sheet_open {
                VMotionPreset::Glide
            } else {
                VMotionPreset::Dismiss
            },
        );
        let moving_h = if self.sheet_spring.pos < 0.02 && tgt_h > 0.0 {
            self.sheet_height_spring = VMotionSpring::new(tgt_h);
            false
        } else {
            let _ = self
                .sheet_height_spring
                .step(tgt_h, dt, VMotionPreset::Fluid);
            let dist = (tgt_h - self.sheet_height_spring.pos).abs();
            let speed = self.sheet_height_spring.vel.abs();
            if dist < 0.5 && speed < 1.0 {
                self.sheet_height_spring.pos = tgt_h;
                self.sheet_height_spring.vel = 0.0;
                false
            } else {
                true
            }
        };

        if !open && !moving_main && self.spring.pos <= 0.005 {
            self.reset();
            return false;
        }
        moving_main || moving_sheet || moving_h
    }

    pub fn capsule_t(&self) -> f32 {
        self.spring.pos.clamp(0.0, 1.0)
    }

    pub fn capsule_alpha(&self) -> f32 {
        ease_out_cubic(self.capsule_t())
    }

    pub fn sheet_t(&self, stagger: bool) -> f32 {
        let base = if stagger {
            ((self.capsule_t() - 0.14) / 0.86).clamp(0.0, 1.0)
        } else {
            self.capsule_t()
        };
        (base * self.sheet_spring.pos.clamp(0.0, 1.0)).clamp(0.0, 1.0)
    }

    pub fn sheet_height(&self) -> f32 {
        self.sheet_height_spring.pos.max(0.0)
    }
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
            VMotionPreset::Glide,
            VMotionPreset::Dismiss,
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

    #[test]
    fn popup_reveal_motion_gates_frame_zero_and_glides_smoothly() {
        let prev = is_reduce_motion();
        set_reduce_motion(false);
        let mut m = PopupRevealMotion::default();
        let t0 = std::time::Instant::now();
        // Mount call
        assert!(m.step_open(true, true, 160.0, t0));
        assert!(m.is_mounted());
        assert_eq!(m.capsule_t(), 0.0);
        // Frame-0 gate holds at 0.0 even after long HWND creation delay
        assert!(m.step_open(true, true, 160.0, t0 + std::time::Duration::from_millis(80)));
        assert_eq!(m.capsule_t(), 0.0);
        // Frame 1 starts moving smoothly with clamped small dt
        assert!(m.step_open(true, true, 160.0, t0 + std::time::Duration::from_millis(96)));
        assert!(m.capsule_t() > 0.0 && m.capsule_t() < 0.25);
        // Settle over ~60 frames for silky Glide spring
        let mut t = t0 + std::time::Duration::from_millis(96);
        for _ in 0..60 {
            t += std::time::Duration::from_millis(16);
            m.step_open(true, true, 160.0, t);
        }
        assert!((m.capsule_t() - 1.0).abs() < 0.02);
        assert!((m.sheet_t(true) - 1.0).abs() < 0.03);
        assert!((m.sheet_height() - 160.0).abs() < 1.0);
        set_reduce_motion(prev);
    }

    #[test]
    fn popup_reveal_motion_mid_flight_reopen_preserves_momentum() {
        let prev = is_reduce_motion();
        set_reduce_motion(false);
        let mut m = PopupRevealMotion::default();
        let mut t = std::time::Instant::now();
        m.step_open(true, false, 0.0, t);
        t += std::time::Duration::from_millis(16);
        m.step_open(true, false, 0.0, t);
        for _ in 0..20 {
            t += std::time::Duration::from_millis(16);
            m.step_open(true, false, 0.0, t);
        }
        let open_pos = m.capsule_t();
        assert!(open_pos > 0.8);
        // Start closing for 3 frames
        for _ in 0..3 {
            t += std::time::Duration::from_millis(16);
            m.step_open(false, false, 0.0, t);
        }
        let mid_close = m.capsule_t();
        assert!(m.is_mounted());
        assert!(mid_close > 0.1 && mid_close < open_pos);
        // Re-open mid-flight: should keep mounted and resume from mid_close
        t += std::time::Duration::from_millis(16);
        m.step_open(true, false, 0.0, t);
        assert!(m.is_mounted());
        assert!(m.capsule_t() >= mid_close * 0.8);
        set_reduce_motion(prev);
    }

    #[test]
    fn popup_reveal_motion_respects_reduce_motion() {
        let prev = is_reduce_motion();
        set_reduce_motion(true);
        let mut m = PopupRevealMotion::default();
        let t0 = std::time::Instant::now();
        assert!(!m.step_open(true, true, 120.0, t0));
        assert!(m.is_mounted());
        assert!((m.capsule_t() - 1.0).abs() < f32::EPSILON);
        assert!((m.sheet_t(true) - 1.0).abs() < f32::EPSILON);
        assert!(!m.step_open(false, false, 0.0, t0));
        assert!(!m.is_mounted());
        assert_eq!(m.capsule_t(), 0.0);
        set_reduce_motion(prev);
    }
}
