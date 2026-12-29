//! `vElements` — VaneOS Persistent & Adaptive UI Layout Engine.
//!
//! Resolves responsive sizing tokens from persisted user density preferences
//! (`Auto` / `Compact` / `Balanced` / `Spacious`) and live window dimensions,
//! and solves exact collision-proof sidebar layout budgets so the bottom dock
//! never clips or collapses at any viewport height or module state.

use eframe::egui::{Pos2, Rect, Vec2};
use vane_core::VElementsDensity;

/// 4pt / 8pt spatial grid tokens for consistent breathing room across Vane UI.
pub const GRID_1: f32 = 4.0;
pub const GRID_2: f32 = 8.0;
pub const GRID_3: f32 = 12.0;
pub const GRID_4: f32 = 16.0;
#[allow(dead_code)]
pub const GRID_5: f32 = 24.0;

/// Strict monotonic typographic hierarchy (readable floor: 11px caption).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VTypeScale {
    pub title: f32,
    pub heading: f32,
    pub body: f32,
    pub label: f32,
    pub caption: f32,
}

impl Default for VTypeScale {
    fn default() -> Self {
        Self {
            title: 22.0,
            heading: 15.0,
            body: 13.5,
            label: 12.0,
            caption: 11.0,
        }
    }
}

/// 4-step corner radius scale for unified shape language across Vane UI.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VRadius {
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
    pub pill: f32,
}

impl Default for VRadius {
    fn default() -> Self {
        Self {
            sm: 6.0,
            md: 8.0,
            lg: 12.0,
            pill: 999.0,
        }
    }
}

/// Calculated 4pt/8pt layout contract shared across the Settings window and cards.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SettingsMetrics {
    pub win_w: f32,
    pub win_h: f32,
    pub header_h: f32,
    pub rail_w: f32,
    pub content_pad_x: i8,
    pub content_pad_y: i8,
    pub card_pad: i8,
    pub card_gap: f32,
    pub card_radius: f32,
    pub section_gap: f32,
    pub title_sub_gap: f32,
    pub body_gap: f32,
    pub control_gap: f32,
    pub control_h: f32,
    pub row_h: f32,
    pub max_content_w: f32,
}

impl Default for SettingsMetrics {
    fn default() -> Self {
        Self {
            win_w: 960.0,
            win_h: 680.0,
            header_h: 68.0,
            rail_w: 240.0,
            content_pad_x: 28,
            content_pad_y: 20,
            card_pad: 20,
            card_gap: 16.0,
            card_radius: 16.0,
            section_gap: 20.0,
            title_sub_gap: 4.0,
            body_gap: 12.0,
            control_gap: 8.0,
            control_h: 32.0,
            row_h: 40.0,
            max_content_w: 760.0,
        }
    }
}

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
    pub type_scale: VTypeScale,
    pub radius: VRadius,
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
            tab_row_h: 24.0,
            acoustics_bar_h: 28.0,
            media_card_h: 68.0,
            dl_pill_h: 40.0,
            dock_row_h: 32.0,
            card_pad: 12,
            corner_radius: 8.0,
            type_scale: VTypeScale::default(),
            radius: VRadius::default(),
        },
        VElementsDensity::Spacious => VElementsTokens {
            resolved_density,
            tab_row_h: 32.0,
            acoustics_bar_h: 36.0,
            media_card_h: 76.0,
            dl_pill_h: 48.0,
            dock_row_h: 36.0,
            card_pad: 20,
            corner_radius: 12.0,
            type_scale: VTypeScale::default(),
            radius: VRadius::default(),
        },
        _ => VElementsTokens {
            resolved_density: VElementsDensity::Balanced,
            tab_row_h: 28.0,
            acoustics_bar_h: 32.0,
            media_card_h: 72.0,
            dl_pill_h: 44.0,
            dock_row_h: 36.0,
            card_pad: 16,
            corner_radius: 12.0,
            type_scale: VTypeScale::default(),
            radius: VRadius::default(),
        },
    }
}

impl SidebarLayoutBudget {
    /// Computes an exact non-overlapping vertical budget for the expanded sidebar.
    ///
    /// Reserves ONE unified Media + Vane Acoustics dock card whenever either media
    /// is active or Vane Acoustics is enabled (zero double-counting gap).
    pub fn compute(
        avail_h: f32,
        has_media: bool,
        has_acoustics: bool,
        has_active_dl: bool,
        tokens: VElementsTokens,
    ) -> Self {
        let media_h = if has_media || has_acoustics {
            tokens.media_card_h + GRID_2
        } else {
            0.0
        };
        let acoustics_h = 0.0;
        let dl_h = if has_active_dl {
            tokens.dl_pill_h + GRID_2
        } else {
            0.0
        };
        let dock_h = tokens.dock_row_h;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollapsedRailSpec {
    pub has_downloads: bool,
    pub has_capture: bool,
    pub has_acoustics: bool,
}

impl CollapsedRailSpec {
    pub const ITEM_GAP: f32 = 5.0;
    pub const DL_H: f32 = 28.0;
    pub const CAPTURE_H: f32 = 30.0;
    pub const ACOUSTICS_H: f32 = 30.0;
    pub const MORE_H: f32 = 28.0;
    pub const CAPTION_H: f32 = 28.0;
    /// Exact vertical gap spacer widget allocated between `...` and the caption cluster.
    pub const CAPTION_SEP_GAP: f32 = 4.0;
    /// Safe bottom clearance below the Close button.
    pub const BOTTOM_SAFE_PAD: f32 = 4.0;
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollapsedRailBudget {
    pub lower_h: f32,
    pub content_h: f32,
    pub lower_top_offset: f32,
    pub close_bottom_y: f32,
    pub max_tabs_h: f32,
}

impl CollapsedRailBudget {
    /// Single-source-of-truth height budget for the 40px collapsed hover rail bottom stack.
    ///
    /// Matches egui's exact vertical cursor advance when each visible widget (including
    /// the separator spacer between `...` and `Min/Max/Close`) is separated by `ITEM_GAP`.
    pub fn compute(rail_avail_h: f32, spec: CollapsedRailSpec) -> Self {
        let mut heights = Self::MORE_H_PLUS_CAPTIONS;
        let mut widget_count: usize = 5; // more + sep + min + max + close
        if spec.has_downloads {
            heights += CollapsedRailSpec::DL_H;
            widget_count += 1;
        }
        if spec.has_capture {
            heights += CollapsedRailSpec::CAPTURE_H;
            widget_count += 1;
        }
        if spec.has_acoustics {
            heights += CollapsedRailSpec::ACOUSTICS_H;
            widget_count += 1;
        }
        let gaps = (widget_count.saturating_sub(1) as f32) * CollapsedRailSpec::ITEM_GAP;
        let content_h = heights + gaps;
        let lower_h = content_h + CollapsedRailSpec::BOTTOM_SAFE_PAD;
        let lower_top_offset = (rail_avail_h - lower_h).max(44.0);
        let close_bottom_y = lower_top_offset + content_h;
        let max_tabs_h = (lower_top_offset - 88.0).max(56.0);
        Self {
            lower_h,
            content_h,
            lower_top_offset,
            close_bottom_y,
            max_tabs_h,
        }
    }

    const MORE_H_PLUS_CAPTIONS: f32 = CollapsedRailSpec::MORE_H
        + CollapsedRailSpec::CAPTION_SEP_GAP
        + (CollapsedRailSpec::CAPTION_H * 3.0);
}

/// Single-source-of-truth height budget for tab action and webpage context menus.
///
/// Guarantees zero dead bottom space and zero clipping when rows and dividers are
/// allocated with `budget.row_h`, `budget.divider_h`, and `budget.header_h`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContextMenuBudget {
    pub header_h: f32,
    pub row_h: f32,
    pub divider_h: f32,
    pub inner_h: f32,
    pub total_h: f32,
}

impl ContextMenuBudget {
    pub const PAD_X: f32 = 8.0;
    pub const PAD_Y: f32 = 8.0;
    pub const ROW_H: f32 = 28.0;
    pub const DIVIDER_H: f32 = 9.0;
    pub const TAB_HEADER_H: f32 = 46.0;

    pub fn compute(header_h: f32, row_count: usize, divider_count: usize) -> Self {
        let inner_h = header_h
            + (row_count as f32) * Self::ROW_H
            + (divider_count as f32) * Self::DIVIDER_H;
        let total_h = (inner_h + Self::PAD_Y * 2.0).round();
        Self {
            header_h,
            row_h: Self::ROW_H,
            divider_h: Self::DIVIDER_H,
            inner_h,
            total_h,
        }
    }
}

/// Clamps a sidebar tooltip strictly inside the sidebar bounds so it can never be
/// clipped behind the adjacent WebView2 HWND on the right edge.
pub fn clamp_sidebar_tooltip_rect(
    sidebar_rect: Rect,
    anchor_rect: Rect,
    tip_size: Vec2,
) -> Rect {
    const PAD: f32 = 6.0;
    let min_x = sidebar_rect.min.x + PAD;
    let max_x = (sidebar_rect.max.x - tip_size.x - PAD).max(min_x);
    let x = (anchor_rect.center().x - tip_size.x * 0.5).clamp(min_x, max_x);

    let below_y = anchor_rect.max.y + PAD;
    let y = if below_y + tip_size.y <= sidebar_rect.max.y - PAD {
        below_y
    } else {
        (anchor_rect.min.y - tip_size.y - PAD).max(sidebar_rect.min.y + PAD)
    };
    Rect::from_min_size(Pos2::new(x.round(), y.round()), tip_size)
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
        assert!((forced.acoustics_bar_h - 28.0).abs() < f32::EPSILON);
    }

    #[test]
    fn tokens_align_to_4pt_grid_and_type_scale_is_monotonic() {
        let on_grid = |v: f32| (v % GRID_1).abs() < 0.001;
        for density in [
            VElementsDensity::Compact,
            VElementsDensity::Balanced,
            VElementsDensity::Spacious,
        ] {
            let t = resolve_tokens(Vec2::new(1280.0, 760.0), density);
            assert!(on_grid(t.tab_row_h));
            assert!(on_grid(t.acoustics_bar_h));
            assert!(on_grid(t.media_card_h));
            assert!(on_grid(t.dl_pill_h));
            assert!(on_grid(t.dock_row_h));
            assert!(on_grid(t.card_pad as f32));
            assert!(on_grid(t.corner_radius));
            let s = t.type_scale;
            assert!(s.caption >= 11.0);
            assert!(s.caption < s.label && s.label < s.body && s.body < s.heading && s.heading < s.title);
            let r = t.radius;
            assert!(r.sm < r.md && r.md < r.lg && r.lg < r.pill);
        }
    }

    #[test]
    fn settings_metrics_align_to_4pt_grid() {
        let on_grid = |v: f32| (v % GRID_1).abs() < 0.001;
        let sm = SettingsMetrics::default();
        assert!(on_grid(sm.win_w));
        assert!(on_grid(sm.win_h));
        assert!(on_grid(sm.header_h));
        assert!(on_grid(sm.rail_w));
        assert!(on_grid(sm.content_pad_x as f32));
        assert!(on_grid(sm.content_pad_y as f32));
        assert!(on_grid(sm.card_pad as f32));
        assert!(on_grid(sm.card_gap));
        assert!(on_grid(sm.card_radius));
        assert!(on_grid(sm.section_gap));
        assert!(on_grid(sm.title_sub_gap));
        assert!(on_grid(sm.body_gap));
        assert!(on_grid(sm.control_gap));
        assert!(on_grid(sm.control_h));
        assert!(on_grid(sm.row_h));
        assert!(on_grid(sm.max_content_w));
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
                            if has_media || has_acoustics {
                                assert!(b.media_h > 0.0);
                            } else {
                                assert_eq!(b.media_h, 0.0);
                            }
                            assert_eq!(b.acoustics_h, 0.0);
                            assert!((b.reserved_bottom_h - (b.media_h + b.dl_h + b.dock_h)).abs() < 0.001);
                            assert!((b.dock_h - tokens.dock_row_h).abs() < f32::EPSILON);
                            if avail_h >= b.reserved_bottom_h + 56.0 {
                                assert!(
                                    (b.middle_scroll_h + b.reserved_bottom_h - avail_h).abs() < 0.01,
                                    "gap or overflow for {density:?} m={has_media} a={has_acoustics} d={has_dl} h={avail_h}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn collapsed_rail_budget_never_clips_caption_buttons_for_any_combination() {
        for has_downloads in [false, true] {
            for has_capture in [false, true] {
                for has_acoustics in [false, true] {
                    let spec = CollapsedRailSpec {
                        has_downloads,
                        has_capture,
                        has_acoustics,
                    };
                    let mut expected_h = CollapsedRailSpec::MORE_H
                        + CollapsedRailSpec::CAPTION_SEP_GAP
                        + CollapsedRailSpec::CAPTION_H * 3.0;
                    let mut widgets = 5usize;
                    if has_downloads {
                        expected_h += CollapsedRailSpec::DL_H;
                        widgets += 1;
                    }
                    if has_capture {
                        expected_h += CollapsedRailSpec::CAPTURE_H;
                        widgets += 1;
                    }
                    if has_acoustics {
                        expected_h += CollapsedRailSpec::ACOUSTICS_H;
                        widgets += 1;
                    }
                    let expected_content =
                        expected_h + ((widgets - 1) as f32) * CollapsedRailSpec::ITEM_GAP;
                    let expected_lower = expected_content + CollapsedRailSpec::BOTTOM_SAFE_PAD;
                    for avail_h in [420.0_f32, 540.0, 680.0, 720.0, 900.0, 1080.0] {
                        let b = CollapsedRailBudget::compute(avail_h, spec);
                        assert!((b.content_h - expected_content).abs() < 0.001);
                        assert!((b.lower_h - expected_lower).abs() < 0.001);
                        assert!(b.lower_top_offset >= 44.0);
                        assert!(b.max_tabs_h >= 56.0);
                        assert!(
                            b.close_bottom_y <= avail_h - CollapsedRailSpec::BOTTOM_SAFE_PAD + 0.01,
                            "clipped captions for dl={has_downloads} cap={has_capture} ac={has_acoustics} h={avail_h}: close_y={} vs avail={avail_h}",
                            b.close_bottom_y
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn context_menu_budget_matches_exact_allocated_height_with_zero_dead_space() {
        for header_h in [0.0_f32, ContextMenuBudget::TAB_HEADER_H] {
            for row_count in 1..=20 {
                for divider_count in 0..=6 {
                    let b = ContextMenuBudget::compute(header_h, row_count, divider_count);
                    let expected_inner = header_h
                        + (row_count as f32) * ContextMenuBudget::ROW_H
                        + (divider_count as f32) * ContextMenuBudget::DIVIDER_H;
                    assert!((b.inner_h - expected_inner).abs() < 0.001);
                    let available_inner = b.total_h - ContextMenuBudget::PAD_Y * 2.0;
                    let delta = (available_inner - expected_inner).abs();
                    assert!(
                        delta <= 0.5,
                        "menu budget drift hdr={header_h} rows={row_count} divs={divider_count}: delta={delta}"
                    );
                }
            }
        }
    }

    #[test]
    fn sidebar_tooltip_rect_stays_strictly_inside_sidebar_bounds() {
        let sb = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(248.0, 760.0));
        // Right-edge Veil button near sidebar boundary
        let veil_btn = Rect::from_min_size(Pos2::new(208.0, 260.0), Vec2::new(28.0, 28.0));
        let tip = Vec2::new(150.0, 26.0);
        let r = clamp_sidebar_tooltip_rect(sb, veil_btn, tip);
        assert!(r.min.x >= sb.min.x + 6.0);
        assert!(r.max.x <= sb.max.x - 6.0);
        assert!(r.min.y >= sb.min.y + 6.0);
        assert!(r.max.y <= sb.max.y - 6.0);

        // Left-edge button
        let left_btn = Rect::from_min_size(Pos2::new(8.0, 12.0), Vec2::new(24.0, 24.0));
        let rl = clamp_sidebar_tooltip_rect(sb, left_btn, tip);
        assert!(rl.min.x >= sb.min.x + 6.0);
        assert!(rl.max.x <= sb.max.x - 6.0);

        // Bottom dock button near bottom edge flips above anchor
        let bot_btn = Rect::from_min_size(Pos2::new(210.0, 722.0), Vec2::new(26.0, 26.0));
        let rb = clamp_sidebar_tooltip_rect(sb, bot_btn, tip);
        assert!(rb.max.y <= bot_btn.min.y);
        assert!(rb.max.x <= sb.max.x - 6.0);
        assert!(rb.min.y >= sb.min.y + 6.0);
    }
}
