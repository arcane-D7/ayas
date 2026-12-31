//! Focus-ring and decoration display-list helpers.

use ayas_scene::{Color, Decoration, DisplayList, Op, Rect};

/// Returns a two-logical-pixel blue ring just outside a node rectangle.
pub fn focus_ring(rect: Rect) -> [Decoration; 4] {
    let t = 2.0_f32.min(rect.width.max(0.0)).min(rect.height.max(0.0));
    let color = Color {
        r: 59,
        g: 130,
        b: 246,
        a: 255,
    };
    [
        Decoration {
            rect: Rect {
                x: rect.x - 2.0,
                y: rect.y - 2.0,
                width: rect.width.max(0.0) + 4.0,
                height: t,
            },
            color,
            radius: 0.0,
        },
        Decoration {
            rect: Rect {
                x: rect.x - 2.0,
                y: rect.bottom(),
                width: rect.width.max(0.0) + 4.0,
                height: t,
            },
            color,
            radius: 0.0,
        },
        Decoration {
            rect: Rect {
                x: rect.x - 2.0,
                y: rect.y,
                width: t,
                height: rect.height.max(0.0),
            },
            color,
            radius: 0.0,
        },
        Decoration {
            rect: Rect {
                x: rect.right(),
                y: rect.y,
                width: t,
                height: rect.height.max(0.0),
            },
            color,
            radius: 0.0,
        },
    ]
}

/// Appends paint-only rectangles in order, preserving decoration stacking.
pub fn append_decorations(
    list: &mut DisplayList,
    decorations: impl IntoIterator<Item = Decoration>,
) {
    list.ops.extend(decorations.into_iter().map(Op::from));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_has_four_outside_edges_and_clamps_tiny_rectangles() {
        let ring = focus_ring(Rect {
            x: 10.0,
            y: 20.0,
            width: 30.0,
            height: 40.0,
        });
        assert_eq!(ring.len(), 4);
        assert_eq!(
            ring[0].rect,
            Rect {
                x: 8.0,
                y: 18.0,
                width: 34.0,
                height: 2.0
            }
        );
        let tiny = focus_ring(Rect {
            x: 1.0,
            y: 2.0,
            width: 0.0,
            height: 0.0,
        });
        assert!(
            tiny.iter()
                .all(|edge| edge.rect.width >= 0.0 && edge.rect.height >= 0.0)
        );
    }

    #[test]
    fn decoration_conversion_has_no_scene_node() {
        let op = Op::from(Decoration {
            rect: Rect::default(),
            color: Color {
                r: 1,
                g: 2,
                b: 3,
                a: 4,
            },
            radius: 1.0,
        });
        assert!(matches!(op, Op::Rect { node: None, .. }));
    }
}
