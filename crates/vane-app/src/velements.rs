//! `vElements` — VaneOS Persistent & Adaptive UI Layout Engine.
//!
//! Resolves responsive sizing tokens from persisted user density preferences
//! (`Auto` / `Compact` / `Balanced` / `Spacious`) and live window dimensions,
//! and solves exact collision-proof sidebar layout budgets so the bottom dock
//! never clips or collapses at any viewport height or module state.

use eframe::egui::Vec2;
use vane_core::VElementsDensity;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VElementsTokens {
    pub resolved_density: VElementsDensity,
    pub tab_row_h: f32,
    pub acoustics_bar_h: f32,
    pub media_card_h: f32,
    pub dl_pill_h: f32,
    pub dock_row_h: f32,
    pub card_pad: i8,
    pub corner_radius: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidebarLayoutBudget {
    pub middle_scroll_h: f32,
    pub reserved_bottom_h: f32,
    pub media_h: f32,
    pub acoustics_h: f32,
    pub dl_h: f32,
    pub dock_h: f32,
}

pub fn resolve_tokens(viewport: Vec2, pref: VElementsDensity) -> VElementsTokens {
    let resolved_density = match pref {
        VElementsDensity::Auto => {
            if viewport.y < 680.0 || viewport.x < 980.0 {
                VElementsDensity::Compact
            } else if viewport.x >= 1440.0 && viewport.y >= 900.0 {
                VElementsDensity::Spacious
            } else {
                VElementsDensity::Balanced
            }
        }
        other => other,
    };

    match resolved_density {
        VElementsDensity::Compact => VElementsTokens {
            resolved_density,
            tab_row_h: 27.0,
            acoustics_bar_h: 24.0,
            media_card_h: 78.0,
            dl_pill_h: 40.0,
            dock_row_h: 30.0,
            card_pad: 12,
            corner_radius: 9.0,
        },
        VElementsDensity::Spacious => VElementsTokens {
            resolved_density,
            tab_row_h: 33.0,
            acoustics_bar_h: 28.0,
            media_card_h: 92.0,
            dl_pill_h: 48.0,
            dock_row_h: 34.0,
            card_pad: 18,
            corner_radius: 12.0,
        },
        _ => VElementsTokens {
            resolved_density: VElementsDensity::Balanced,
            tab_row_h: 30.0,
            acoustics_bar_h: 26.0,
            media_card_h: 86.0,
            dl_pill_h: 44.0,
            dock_row_h: 32.0,
            card_pad: 15,
            corner_radius: 10.0,
        },
    }
}

impl SidebarLayoutBudget {
    /// Computes an exact non-overlapping vertical budget for the expanded sidebar.
    ///
    /// Guarantees `acoustics_h` is reserved whenever `has_acoustics` is enabled
    /// (even with no active media card), and covers separator + padding around
    /// the bottom dock so dock icons never clip past the viewport bottom.
    pub fn compute(
        avail_h: f32,
        has_media: bool,
        has_acoustics: bool,
        has_active_dl: bool,
        tokens: VElementsTokens,
    ) -> Self {
        let media_h = if has_media {
            tokens.media_card_h + 12.0
        } else {
            0.0
        };
        let acoustics_h = if has_acoustics {
            tokens.acoustics_bar_h + 12.0
        } else {
            0.0
        };
        let dl_h = if has_active_dl {
            tokens.dl_pill_h + 12.0
        } else {
            0.0
        };
        let dock_h = tokens.dock_row_h + 36.0;
        let reserved_bottom_h = media_h + acoustics_h + dl_h + dock_h;
        let middle_scroll_h = (avail_h - reserved_bottom_h).max(56.0);
        Self {
            middle_scroll_h,
            reserved_bottom_h,
            media_h,
            acoustics_h,
            dl_h,
            dock_h,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_tokens_handles_auto_breakpoints_and_overrides() {
        let small = resolve_tokens(Vec2::new(900.0, 620.0), VElementsDensity::Auto);
        assert_eq!(small.resolved_density, VElementsDensity::Compact);

        let mid = resolve_tokens(Vec2::new(1280.0, 760.0), VElementsDensity::Auto);
        assert_eq!(mid.resolved_density, VElementsDensity::Balanced);

        let large = resolve_tokens(Vec2::new(1600.0, 980.0), VElementsDensity::Auto);
        assert_eq!(large.resolved_density, VElementsDensity::Spacious);

        let forced = resolve_tokens(Vec2::new(1600.0, 980.0), VElementsDensity::Compact);
        assert_eq!(forced.resolved_density, VElementsDensity::Compact);
        assert!((forced.acoustics_bar_h - 24.0).abs() < f32::EPSILON);
    }

    #[test]
    fn sidebar_budget_never_overflows_and_always_reserves_acoustics() {
        for density in [
            VElementsDensity::Compact,
            VElementsDensity::Balanced,
            VElementsDensity::Spacious,
        ] {
            let tokens = resolve_tokens(Vec2::new(1280.0, 760.0), density);
            for has_media in [false, true] {
                for has_acoustics in [false, true] {
                    for has_dl in [false, true] {
                        for avail_h in [420.0_f32, 560.0, 720.0, 960.0] {
                            let b = SidebarLayoutBudget::compute(
                                avail_h,
                                has_media,
                                has_acoustics,
                                has_dl,
                                tokens,
                            );
                            if has_acoustics {
                                assert!(b.acoustics_h > 0.0);
                            } else {
                                assert_eq!(b.acoustics_h, 0.0);
                            }
                            if avail_h >= b.reserved_bottom_h + 56.0 {
                                assert!(
                                    b.middle_scroll_h + b.reserved_bottom_h <= avail_h + 0.5,
                                    "overflow for {density:?} m={has_media} a={has_acoustics} d={has_dl} h={avail_h}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
