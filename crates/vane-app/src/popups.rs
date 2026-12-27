//! Shared floating popup `ViewportBuilder` helpers for Vane.
//!
//! Centralizes the Windows WGL opaque-window invariant (`.with_transparent(false)`),
//! borderless chrome (`.with_decorations(false)`), taskbar hiding, and always-on-top
//! layering so floating popups never drift or accidentally trigger black WGL borders.

use eframe::egui;

/// Builds a standard non-resizable borderless opaque floating popup viewport.
pub fn make_popup_viewport_builder(
    title: &str,
    pos: egui::Pos2,
    size: egui::Vec2,
    active: bool,
) -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_title(title)
        .with_decorations(false)
        .with_transparent(false)
        .with_resizable(false)
        .with_taskbar(false)
        .with_active(active)
        .with_window_level(egui::WindowLevel::AlwaysOnTop)
        .with_position(pos)
        .with_inner_size(size)
}

/// Builds a resizable borderless opaque floating popup/tool viewport (e.g. PiP, Settings).
pub fn make_resizable_popup_viewport_builder(
    title: &str,
    pos: egui::Pos2,
    size: egui::Vec2,
    min_size: egui::Vec2,
    active: bool,
) -> egui::ViewportBuilder {
    egui::ViewportBuilder::default()
        .with_title(title)
        .with_decorations(false)
        .with_transparent(false)
        .with_resizable(true)
        .with_taskbar(false)
        .with_active(active)
        .with_window_level(egui::WindowLevel::AlwaysOnTop)
        .with_position(pos)
        .with_inner_size(size)
        .with_min_inner_size(min_size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_popup_enforces_opaque_borderless_invariants() {
        let b = make_popup_viewport_builder(
            "Vane Test",
            egui::pos2(100.0, 80.0),
            egui::vec2(280.0, 200.0),
            true,
        );
        assert_eq!(b.title.as_deref(), Some("Vane Test"));
        assert_eq!(b.decorations, Some(false));
        assert_eq!(b.transparent, Some(false));
        assert_eq!(b.resizable, Some(false));
        assert_eq!(b.taskbar, Some(false));
        assert_eq!(b.active, Some(true));
        assert_eq!(b.inner_size, Some(egui::vec2(280.0, 200.0)));
    }

    #[test]
    fn resizable_popup_preserves_min_size_and_opaque_invariant() {
        let b = make_resizable_popup_viewport_builder(
            "Vane PiP",
            egui::pos2(20.0, 40.0),
            egui::vec2(420.0, 236.0),
            egui::vec2(240.0, 135.0),
            false,
        );
        assert_eq!(b.title.as_deref(), Some("Vane PiP"));
        assert_eq!(b.decorations, Some(false));
        assert_eq!(b.transparent, Some(false));
        assert_eq!(b.resizable, Some(true));
        assert_eq!(b.taskbar, Some(false));
        assert_eq!(b.active, Some(false));
        assert_eq!(b.min_inner_size, Some(egui::vec2(240.0, 135.0)));
    }
}
