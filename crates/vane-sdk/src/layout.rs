//! Real CSS Flexbox & CSS Grid layout solver powered by **`taffy`**.

use taffy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VLayoutRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Computes a responsive CSS Grid card layout using `taffy`.
///
/// Returns `(card_rects, total_container_height)`.
pub fn compute_card_grid_layout(
    avail_w: f32,
    count: usize,
    min_card_w: f32,
    card_h: f32,
    gap: f32,
) -> (Vec<VLayoutRect>, f32) {
    if count == 0 {
        return (Vec::new(), 0.0);
    }
    let w = avail_w.max(160.0);
    let cols = (((w + gap) / (min_card_w + gap)).floor() as usize).clamp(1, 4);
    let mut tree: TaffyTree<()> = TaffyTree::new();

    let mut children = Vec::with_capacity(count);
    for _ in 0..count {
        let leaf = tree
            .new_leaf(Style {
                size: Size {
                    width: auto(),
                    height: length(card_h),
                },
                ..Default::default()
            })
            .expect("taffy leaf");
        children.push(leaf);
    }

    let root = tree
        .new_with_children(
            Style {
                display: Display::Grid,
                size: Size {
                    width: length(w),
                    height: auto(),
                },
                grid_template_columns: (0..cols).map(|_| fr(1.0_f32)).collect(),
                gap: Size {
                    width: length(gap),
                    height: length(gap),
                },
                ..Default::default()
            },
            &children,
        )
        .expect("taffy grid root");

    let avail = Size {
        width: AvailableSpace::Definite(w),
        height: AvailableSpace::MaxContent,
    };
    let _ = tree.compute_layout(root, avail);

    let root_lay = tree.layout(root).expect("grid layout");
    let rects = children
        .into_iter()
        .map(|cid| {
            let l = tree.layout(cid).expect("card layout");
            VLayoutRect {
                x: l.location.x,
                y: l.location.y,
                width: l.size.width,
                height: l.size.height,
            }
        })
        .collect();
    (rects, root_lay.size.height)
}

/// Computes a responsive Flexbox hero media + metadata layout using `taffy`.
///
/// Switches automatically from horizontal `Row` (`>= 640px`) to vertical `Column`.
pub fn compute_hero_flex_layout(
    avail_w: f32,
    media_aspect: f32,
    info_min_h: f32,
    gap: f32,
) -> (VLayoutRect, VLayoutRect, f32) {
    let w = avail_w.max(220.0);
    let horizontal = w >= 640.0;
    let aspect = media_aspect.clamp(1.0, 2.4);

    let (media_w, media_h) = if horizontal {
        let mw = ((w - gap) * 0.56).round().clamp(240.0, 620.0);
        (mw, (mw / aspect).round().max(160.0))
    } else {
        (w, (w / aspect).round().clamp(160.0, 380.0))
    };

    let mut tree: TaffyTree<()> = TaffyTree::new();
    let media_node = tree
        .new_leaf(Style {
            size: Size {
                width: length(media_w),
                height: length(media_h),
            },
            flex_shrink: 0.0,
            ..Default::default()
        })
        .expect("media leaf");

    let info_node = tree
        .new_leaf(Style {
            flex_grow: if horizontal { 1.0 } else { 0.0 },
            size: Size {
                width: if horizontal { auto() } else { length(w) },
                height: auto(),
            },
            min_size: Size {
                width: length(180.0_f32),
                height: length(if horizontal { media_h.max(info_min_h) } else { info_min_h }),
            },
            ..Default::default()
        })
        .expect("info leaf");

    let root = tree
        .new_with_children(
            Style {
                display: Display::Flex,
                flex_direction: if horizontal {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                align_items: Some(AlignItems::Stretch),
                gap: Size {
                    width: length(gap),
                    height: length(gap),
                },
                size: Size {
                    width: length(w),
                    height: auto(),
                },
                ..Default::default()
            },
            &[media_node, info_node],
        )
        .expect("hero flex root");

    let _ = tree.compute_layout(
        root,
        Size {
            width: AvailableSpace::Definite(w),
            height: AvailableSpace::MaxContent,
        },
    );

    let root_l = tree.layout(root).expect("hero layout");
    let ml = tree.layout(media_node).expect("media layout");
    let il = tree.layout(info_node).expect("info layout");

    (
        VLayoutRect {
            x: ml.location.x,
            y: ml.location.y,
            width: ml.size.width,
            height: ml.size.height,
        },
        VLayoutRect {
            x: il.location.x,
            y: il.location.y,
            width: il.size.width,
            height: il.size.height,
        },
        root_l.size.height,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_layout_adapts_columns_and_never_overlaps() {
        let (r4, h4) = compute_card_grid_layout(1000.0, 8, 220.0, 200.0, 14.0);
        assert_eq!(r4.len(), 8);
        assert!((r4[0].y - r4[3].y).abs() < 0.5, "first row should have 4 cards");
        assert!(r4[4].y > r4[0].y + 200.0, "second row should sit below first");
        assert!(h4 >= 414.0);

        let (r2, _) = compute_card_grid_layout(520.0, 4, 220.0, 180.0, 12.0);
        assert!((r2[0].y - r2[1].y).abs() < 0.5);
        assert!(r2[2].y > r2[0].y + 180.0);

        let (r1, _) = compute_card_grid_layout(260.0, 2, 220.0, 180.0, 12.0);
        assert!(r1[1].y > r1[0].y + 180.0);
    }

    #[test]
    fn hero_flex_switches_between_row_and_column() {
        let (m_wide, i_wide, _) = compute_hero_flex_layout(900.0, 16.0 / 9.0, 200.0, 18.0);
        assert!(i_wide.x > m_wide.x + m_wide.width, "wide viewport should lay out horizontally");
        assert!((m_wide.y - i_wide.y).abs() < 0.5);

        let (m_narrow, i_narrow, _) = compute_hero_flex_layout(420.0, 16.0 / 9.0, 180.0, 16.0);
        assert!(i_narrow.y > m_narrow.y + m_narrow.height, "narrow viewport should stack vertically");
    }
}
