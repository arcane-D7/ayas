//! Ordered display-list painting for laid-out scenes.

use crate::tree::{Scene, SceneNode};
use crate::{DisplayList, Layout, Op, Point, Rect};
use ayas_style::Edges;

/// Convert a scene and its computed bounds to ordered background, border, and text ops.
/// Borders are represented as solid outer rectangles, followed by inset background fills.
pub fn build_display_list(scene: &Scene, layout: &Layout) -> DisplayList {
    let mut list = DisplayList::default();
    let mut text_engine = crate::text::TextEngine::default();
    paint_node(&scene.root, layout, &mut list, &mut text_engine, 0.0);
    list
}

fn paint_node(
    node: &SceneNode,
    layout: &Layout,
    list: &mut DisplayList,
    text_engine: &mut crate::text::TextEngine,
    offset: f32,
) {
    let Some(rect) = layout.get(node.id) else {
        return;
    };
    let visible_rect = Rect {
        y: rect.y - offset,
        ..rect
    };
    paint_box(node, visible_rect, list);
    if let Some(text) = &node.text {
        paint_text(node, visible_rect, text, list, text_engine);
    }
    let mut children = Vec::new();
    let child_offset = offset
        + if node.overflow_y == ayas_style::Overflow::Scroll {
            node.scroll_offset
        } else {
            0.0
        };
    for child in &node.children {
        let mut nested = DisplayList::default();
        paint_node(child, layout, &mut nested, text_engine, child_offset);
        children.extend(nested.ops);
    }
    if node.overflow_y == ayas_style::Overflow::Scroll && !children.is_empty() {
        // The high tag keeps scene-layer identities disjoint from ordinary ids.
        list.ops.push(Op::Layer {
            id: 0x4c41_5900_0000_0000 | node.id.0,
            children: vec![Op::Clip {
                rect: visible_rect,
                children,
            }],
        });
    } else if node.overflow_y != ayas_style::Overflow::Visible && !children.is_empty() {
        list.ops.push(Op::Clip {
            rect: visible_rect,
            children,
        });
    } else {
        list.ops.extend(children);
    }
}

fn paint_box(node: &SceneNode, rect: Rect, list: &mut DisplayList) {
    if let Some(color) = node
        .style
        .border_color
        .filter(|_| edges_positive(node.style.border_width))
    {
        list.ops.push(Op::Rect {
            node: Some(node.id),
            rect,
            color,
            radius: node.style.radius,
        });
    }
    if let Some(color) = node.style.background {
        let inset = node.style.border_width;
        let inner = Rect {
            x: rect.x + inset.left,
            y: rect.y + inset.top,
            width: (rect.width - inset.left - inset.right).max(0.0),
            height: (rect.height - inset.top - inset.bottom).max(0.0),
        };
        if inner.area() > 0.0 {
            list.ops.push(Op::Rect {
                node: Some(node.id),
                rect: inner,
                color,
                radius: node.style.radius,
            });
        }
    }
}

fn paint_text(
    node: &SceneNode,
    rect: Rect,
    text: &str,
    list: &mut DisplayList,
    engine: &mut crate::text::TextEngine,
) {
    let size = node.style.font_size.unwrap_or(16.0);
    let weight = node.style.font_weight.unwrap_or(400);
    let shaped = engine.shape(text, size, weight, Some(rect.width));
    list.ops.push(Op::TextRun {
        node: Some(node.id),
        origin: Point {
            x: rect.x,
            y: rect.y,
        },
        text_preview: text.to_owned(),
        size,
        weight,
        color: node.style.color.unwrap_or(crate::Color {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        }),
        font: shaped.font,
        glyphs: shaped.glyphs,
        width: shaped.width,
        height: shaped.height,
    });
}

fn edges_positive(edges: Edges) -> bool {
    edges.top > 0.0 || edges.right > 0.0 || edges.bottom > 0.0 || edges.left > 0.0
}
