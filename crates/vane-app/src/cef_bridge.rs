//! High-craft input, smooth-scroll physics, clipboard, and DSP bridge between
//! `eframe::egui` and `vane_engine::CefOsrManager`.

use std::time::Instant;

use eframe::egui;
use vane_core::AppStateSnapshot;
use vane_engine::{CefCursorKind, CefOsrManager, MouseButtonType, VaneAudioDspConfig};

pub const EVENTFLAG_SHIFT_DOWN: u32 = 1 << 1;
pub const EVENTFLAG_CONTROL_DOWN: u32 = 1 << 2;
pub const EVENTFLAG_ALT_DOWN: u32 = 1 << 3;
pub const EVENTFLAG_LEFT_MOUSE_BUTTON: u32 = 1 << 4;
pub const EVENTFLAG_MIDDLE_MOUSE_BUTTON: u32 = 1 << 5;
pub const EVENTFLAG_RIGHT_MOUSE_BUTTON: u32 = 1 << 6;

/// Per-tab input state eliminating redundant IPC traffic and powering smooth inertial scrolling.
#[derive(Default)]
pub struct CefInputState {
    last_mouse: Option<(i32, i32, u32)>,
    was_hovered: bool,
    scroll_vel_x: f32,
    scroll_vel_y: f32,
    scroll_rem_x: f32,
    scroll_rem_y: f32,
    scroll_anchor: (i32, i32),
    scroll_mods: u32,
    last_tick: Option<Instant>,
}

pub fn build_dsp_config_from_state(state: &AppStateSnapshot) -> VaneAudioDspConfig {
    VaneAudioDspConfig {
        enabled: state.enable_vane_acoustics,
        boost_pct: state.audio_boost_pct,
        eq_bands: state.audio_eq_bands,
        spatial_width: state.audio_spatial_width,
        ambience: state.audio_ambience,
        stage_depth: state.audio_stage_depth,
        tweeter_air: state.audio_tweeter_air,
        sub_bass: state.audio_sub_bass,
        lr_balance: state.audio_lr_balance,
        headphone_mode: state.audio_headphone_mode,
    }
}

pub fn cef_modifiers_from_egui(mods: egui::Modifiers) -> u32 {
    let mut flags = 0u32;
    if mods.shift {
        flags |= EVENTFLAG_SHIFT_DOWN;
    }
    if mods.ctrl || mods.command {
        flags |= EVENTFLAG_CONTROL_DOWN;
    }
    if mods.alt {
        flags |= EVENTFLAG_ALT_DOWN;
    }
    flags
}

pub fn egui_cursor_from_cef(c: CefCursorKind) -> egui::CursorIcon {
    match c {
        CefCursorKind::Default => egui::CursorIcon::Default,
        CefCursorKind::Pointer => egui::CursorIcon::PointingHand,
        CefCursorKind::Text => egui::CursorIcon::Text,
        CefCursorKind::Crosshair => egui::CursorIcon::Crosshair,
        CefCursorKind::Wait => egui::CursorIcon::Wait,
        CefCursorKind::NotAllowed => egui::CursorIcon::NotAllowed,
        CefCursorKind::ResizeH => egui::CursorIcon::ResizeHorizontal,
        CefCursorKind::ResizeV => egui::CursorIcon::ResizeVertical,
        CefCursorKind::Move => egui::CursorIcon::Move,
    }
}

pub fn egui_key_to_vk(key: egui::Key) -> Option<i32> {
    use egui::Key::*;
    let vk = match key {
        ArrowDown => 0x28,
        ArrowLeft => 0x25,
        ArrowRight => 0x27,
        ArrowUp => 0x26,
        Escape => 0x1B,
        Tab => 0x09,
        Backspace => 0x08,
        Enter => 0x0D,
        Space => 0x20,
        Insert => 0x2D,
        Delete => 0x2E,
        Home => 0x24,
        End => 0x23,
        PageUp => 0x21,
        PageDown => 0x22,
        Copy => 0x43,
        Cut => 0x58,
        Paste => 0x56,
        Colon | Semicolon => 0xBA,
        Comma => 0xBC,
        Minus => 0xBD,
        Period => 0xBE,
        Plus | Equals => 0xBB,
        Slash => 0xBF,
        Backslash => 0xDC,
        OpenBracket => 0xDB,
        CloseBracket => 0xDD,
        Backtick => 0xC0,
        Quote => 0xDE,
        Num0 => 0x30,
        Num1 => 0x31,
        Num2 => 0x32,
        Num3 => 0x33,
        Num4 => 0x34,
        Num5 => 0x35,
        Num6 => 0x36,
        Num7 => 0x37,
        Num8 => 0x38,
        Num9 => 0x39,
        A => 0x41,
        B => 0x42,
        C => 0x43,
        D => 0x44,
        E => 0x45,
        F => 0x46,
        G => 0x47,
        H => 0x48,
        I => 0x49,
        J => 0x4A,
        K => 0x4B,
        L => 0x4C,
        M => 0x4D,
        N => 0x4E,
        O => 0x4F,
        P => 0x50,
        Q => 0x51,
        R => 0x52,
        S => 0x53,
        T => 0x54,
        U => 0x55,
        V => 0x56,
        W => 0x57,
        X => 0x58,
        Y => 0x59,
        Z => 0x5A,
        F1 => 0x70,
        F2 => 0x71,
        F3 => 0x72,
        F4 => 0x73,
        F5 => 0x74,
        F6 => 0x75,
        F7 => 0x76,
        F8 => 0x77,
        F9 => 0x78,
        F10 => 0x79,
        F11 => 0x7A,
        F12 => 0x7B,
        _ => return None,
    };
    Some(vk)
}

#[allow(clippy::too_many_arguments)]
pub fn forward_egui_input_to_cef(
    ui: &egui::Ui,
    cef: &CefOsrManager,
    tab_id: u64,
    rect: egui::Rect,
    resp: &egui::Response,
    focused_tab: &mut Option<u64>,
    state: &mut CefInputState,
    allow_keyboard: bool,
) {
    let ctx = ui.ctx();
    let now = Instant::now();
    let dt = state
        .last_tick
        .map(|t| (now - t).as_secs_f32().clamp(0.001, 0.05))
        .unwrap_or(0.016);
    state.last_tick = Some(now);

    let hovered = resp.hovered();
    let events = ctx.input(|i| {
        (
            i.events.clone(),
            i.modifiers,
            i.pointer.hover_pos(),
            i.pointer.primary_down(),
            i.pointer.middle_down(),
            i.pointer.secondary_down(),
        )
    });
    let (ev_list, mods, hover_pos, p_down, m_down, s_down) = events;
    let mut base_mod = cef_modifiers_from_egui(mods);
    if p_down {
        base_mod |= EVENTFLAG_LEFT_MOUSE_BUTTON;
    }
    if m_down {
        base_mod |= EVENTFLAG_MIDDLE_MOUSE_BUTTON;
    }
    if s_down {
        base_mod |= EVENTFLAG_RIGHT_MOUSE_BUTTON;
    }

    // Deduplicated mouse move & clean single hover-leave event
    if let Some(pos) = hover_pos {
        if rect.contains(pos) {
            let x = (pos.x - rect.min.x).round() as i32;
            let y = (pos.y - rect.min.y).round() as i32;
            let key = (x, y, base_mod);
            if state.last_mouse != Some(key) {
                cef.send_mouse_move(tab_id, x, y, base_mod, false);
                state.last_mouse = Some(key);
            }
            state.was_hovered = true;
            state.scroll_anchor = (x, y);
            state.scroll_mods = base_mod;
        } else if state.was_hovered && !p_down {
            cef.send_mouse_move(tab_id, -1, -1, base_mod, true);
            state.was_hovered = false;
            state.last_mouse = None;
        }
    } else if state.was_hovered && !p_down {
        cef.send_mouse_move(tab_id, -1, -1, base_mod, true);
        state.was_hovered = false;
        state.last_mouse = None;
    }

    let is_focused = *focused_tab == Some(tab_id);
    for ev in &ev_list {
        match ev {
            egui::Event::MouseWheel {
                unit,
                delta,
                modifiers,
            } if hovered => {
                let (dx_in, dy_in) = if modifiers.shift && delta.x.abs() < 0.01 {
                    (delta.y, 0.0)
                } else {
                    (delta.x, delta.y)
                };
                match unit {
                    egui::MouseWheelUnit::Line => {
                        // Smooth kinetic velocity for discrete wheel ticks
                        state.scroll_vel_x += dx_in * 115.0;
                        state.scroll_vel_y += dy_in * 115.0;
                    }
                    egui::MouseWheelUnit::Page => {
                        state.scroll_vel_x += dx_in * rect.width() * 0.85;
                        state.scroll_vel_y += dy_in * rect.height() * 0.85;
                    }
                    egui::MouseWheelUnit::Point => {
                        // Crisp 1:1 precision trackpad glide with sub-pixel accumulator
                        state.scroll_rem_x += dx_in * 1.35;
                        state.scroll_rem_y += dy_in * 1.35;
                    }
                }
                state.scroll_mods = cef_modifiers_from_egui(*modifiers);
            }
            egui::Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers,
            } => {
                if !rect.contains(*pos) {
                    if *pressed && is_focused {
                        *focused_tab = None;
                        cef.send_focus(tab_id, false);
                    }
                    continue;
                }
                let x = (pos.x - rect.min.x).round() as i32;
                let y = (pos.y - rect.min.y).round() as i32;
                let btn = match button {
                    egui::PointerButton::Primary => MouseButtonType::LEFT,
                    egui::PointerButton::Middle => MouseButtonType::MIDDLE,
                    egui::PointerButton::Secondary => MouseButtonType::RIGHT,
                    _ => continue,
                };
                if *pressed && *focused_tab != Some(tab_id) {
                    *focused_tab = Some(tab_id);
                    cef.send_focus(tab_id, true);
                }
                let click_count = if resp.double_clicked() {
                    2
                } else if resp.triple_clicked() {
                    3
                } else {
                    1
                };
                let mut m = cef_modifiers_from_egui(*modifiers);
                if *pressed {
                    m |= match btn {
                        MouseButtonType::LEFT => EVENTFLAG_LEFT_MOUSE_BUTTON,
                        MouseButtonType::MIDDLE => EVENTFLAG_MIDDLE_MOUSE_BUTTON,
                        MouseButtonType::RIGHT => EVENTFLAG_RIGHT_MOUSE_BUTTON,
                        _ => 0,
                    };
                }
                cef.send_mouse_click(tab_id, x, y, btn, !*pressed, click_count, m);
            }
            egui::Event::Copy if allow_keyboard && is_focused => {
                cef.copy(tab_id);
            }
            egui::Event::Cut if allow_keyboard && is_focused => {
                cef.cut(tab_id);
            }
            egui::Event::Paste(_) if allow_keyboard && is_focused => {
                cef.paste(tab_id);
            }
            egui::Event::Key {
                key,
                pressed,
                modifiers,
                ..
            } if allow_keyboard && is_focused => {
                let ctrl = modifiers.ctrl || modifiers.command;
                // Skip browser shell global shortcuts so Ctrl+L / Ctrl+T / Ctrl+W / Ctrl+Space still work.
                let shell_shortcut = ctrl
                    && matches!(
                        key,
                        egui::Key::L
                            | egui::Key::T
                            | egui::Key::W
                            | egui::Key::Space
                            | egui::Key::Num1
                            | egui::Key::Num2
                    );
                if shell_shortcut {
                    continue;
                }
                if *pressed && ctrl {
                    match key {
                        egui::Key::A => {
                            cef.select_all(tab_id);
                            continue;
                        }
                        egui::Key::Z if modifiers.shift => {
                            cef.redo(tab_id);
                            continue;
                        }
                        egui::Key::Z => {
                            cef.undo(tab_id);
                            continue;
                        }
                        egui::Key::Y => {
                            cef.redo(tab_id);
                            continue;
                        }
                        _ => {}
                    }
                }
                if let Some(vk) = egui_key_to_vk(*key) {
                    cef.send_key_event(tab_id, vk, *pressed, cef_modifiers_from_egui(*modifiers));
                }
                if *pressed && *key == egui::Key::Enter {
                    cef.send_char_event(tab_id, '\r', cef_modifiers_from_egui(*modifiers));
                }
            }
            egui::Event::Text(text) if allow_keyboard && is_focused => {
                for ch in text.chars() {
                    cef.send_char_event(tab_id, ch, base_mod);
                }
            }
            _ => {}
        }
    }

    // Integrate exponential smooth-scroll velocity into sub-pixel wheel accumulator
    let frac = 1.0 - (-dt * 18.0).exp();
    if state.scroll_vel_x.abs() > 0.05 || state.scroll_vel_y.abs() > 0.05 {
        let step_x = state.scroll_vel_x * frac;
        let step_y = state.scroll_vel_y * frac;
        state.scroll_vel_x -= step_x;
        state.scroll_vel_y -= step_y;
        state.scroll_rem_x += step_x;
        state.scroll_rem_y += step_y;
        if state.scroll_vel_x.hypot(state.scroll_vel_y) > 0.6 {
            ctx.request_repaint();
        } else {
            state.scroll_vel_x = 0.0;
            state.scroll_vel_y = 0.0;
        }
    }
    let dx = state.scroll_rem_x.trunc() as i32;
    let dy = state.scroll_rem_y.trunc() as i32;
    if dx != 0 || dy != 0 {
        state.scroll_rem_x -= dx as f32;
        state.scroll_rem_y -= dy as f32;
        cef.send_mouse_wheel(
            tab_id,
            state.scroll_anchor.0,
            state.scroll_anchor.1,
            dx,
            dy,
            state.scroll_mods,
        );
    }
}
