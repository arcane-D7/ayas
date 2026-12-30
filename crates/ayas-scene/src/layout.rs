//! Taffy conversion and absolute scene layout.

use std::collections::HashMap;

use ayas_style::{
    AlignItems, Display, Edges, FlexDirection, FlexWrap, JustifyContent, Length, Position,
    Style as NativeStyle,
};
use taffy::prelude::{
    AvailableSpace, Dimension, Display as TaffyDisplay, FlexDirection as TaffyFlexDirection,
    FlexWrap as TaffyFlexWrap, LengthPercentage, LengthPercentageAuto, NodeId, Size as TaffySize,
    Style as TaffyStyle, TaffyTree, auto, length, percent,
};

use crate::tree::{Scene, SceneNode};
use crate::{DisplayList, Op, Point, Rect, SceneNodeId};

/// Absolute scene bounds keyed by stable source ids.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layout {
    /// Font bytes referenced by shaped text runs.
    pub fonts: crate::text::FontCatalog,
    /// Bounds of visible nodes in deterministic pre-order.
    pub rects: Vec<(SceneNodeId, Rect)>,
}

impl Layout {
    /// Find a node's absolute bounds.
    pub fn get(&self, id: SceneNodeId) -> Option<Rect> {
        self.rects
            .iter()
            .find_map(|(node, rect)| (*node == id).then_some(*rect))
    }
}

/// Lay out a scene using a definite viewport and approximate deterministic text metrics.
pub fn layout_scene(scene: &Scene) -> Layout {
    let mut tree: TaffyTree<Option<TextMeasure>> = TaffyTree::new();
    let mut text_engine = crate::text::TextEngine::default();
    let mut ids = HashMap::new();
    let Ok(root) = add_node(&mut tree, &scene.root, &mut ids) else {
        return Layout::default();
    };
    let viewport = taffy::geometry::Size {
        width: scene.viewport.width.max(0.0),
        height: scene.viewport.height.max(0.0),
    };
    if let Ok(existing) = tree.style(root) {
        let mut root_style = existing.clone();
        root_style.size = taffy::geometry::Size {
            width: length(viewport.width),
            height: length(viewport.height),
        };
        let _ = tree.set_style(root, root_style);
    }
    let available = taffy::geometry::Size {
        width: AvailableSpace::Definite(viewport.width),
        height: AvailableSpace::Definite(viewport.height),
    };
    let _ = tree.compute_layout_with_measure(root, available, |inputs, _id, context, style| {
        taffy::compute_leaf_layout(
            inputs,
            style,
            |_, _| 0.0,
            |known, available| {
                context
                    .as_ref()
                    .and_then(|measure| measure.as_ref())
                    .map_or(taffy::geometry::Size::ZERO, |measure| {
                        measure_text(measure, known, available, &mut text_engine)
                    })
            },
        )
    });
    let mut result = Layout {
        fonts: text_engine.catalog().clone(),
        ..Layout::default()
    };
    collect_layout(&tree, root, &ids, Point::default(), &mut result);
    result
}

#[derive(Clone)]
struct TextMeasure {
    text: String,
    font_size: f32,
    line_height: f32,
    weight: u16,
}

fn add_node(
    tree: &mut TaffyTree<Option<TextMeasure>>,
    node: &SceneNode,
    ids: &mut HashMap<NodeId, SceneNodeId>,
) -> Result<NodeId, taffy::TaffyError> {
    let style = map_style(&node.style);
    let taffy_id = if let Some(text) = &node.text {
        let measure = TextMeasure {
            text: text.clone(),
            font_size: node.style.font_size.unwrap_or(16.0),
            line_height: node.style.line_height.unwrap_or(0.0),
            weight: node.style.font_weight.unwrap_or(400),
        };
        tree.new_leaf_with_context(style, Some(measure))?
    } else {
        let children: Result<Vec<_>, _> = node
            .children
            .iter()
            .map(|child| add_node(tree, child, ids))
            .collect();
        tree.new_with_children(style, &children?)?
    };
    ids.insert(taffy_id, node.id);
    Ok(taffy_id)
}

fn map_style(native: &NativeStyle) -> TaffyStyle {
    let display = match native.display.unwrap_or(Display::Block) {
        Display::None => TaffyDisplay::None,
        Display::Flex | Display::InlineFlex => TaffyDisplay::Flex,
        Display::Grid => TaffyDisplay::Grid,
        _ => TaffyDisplay::Block,
    };
    let mut style = TaffyStyle {
        position: match native.position.unwrap_or(Position::Static) {
            Position::Absolute => taffy::Position::Absolute,
            _ => taffy::Position::Relative,
        },
        inset: inset_lpa(native.inset),
        display,
        gap: TaffySize {
            width: length(native.gap),
            height: length(native.gap),
        },
        padding: edge_lp(native.padding),
        border: edge_lp(native.border_width),
        margin: edge_lpa(native.margin),
        size: TaffySize {
            width: dimension(native.width),
            height: dimension(native.height),
        },
        flex_grow: native.flex_grow.unwrap_or(0.0),
        min_size: TaffySize {
            width: min_dimension(native.min_width),
            height: min_dimension(native.min_height),
        },
        max_size: TaffySize {
            width: min_dimension(native.max_width),
            height: min_dimension(native.max_height),
        },
        ..TaffyStyle::default()
    };
    apply_flex_style(native, &mut style);
    style
}

fn apply_flex_style(native: &NativeStyle, style: &mut TaffyStyle) {
    style.flex_direction = match native.flex_direction.unwrap_or(FlexDirection::Column) {
        FlexDirection::Row => TaffyFlexDirection::Row,
        FlexDirection::RowReverse => TaffyFlexDirection::RowReverse,
        FlexDirection::Column => TaffyFlexDirection::Column,
        FlexDirection::ColumnReverse => TaffyFlexDirection::ColumnReverse,
    };
    style.flex_wrap = match native.flex_wrap.unwrap_or(FlexWrap::NoWrap) {
        FlexWrap::Wrap => TaffyFlexWrap::Wrap,
        FlexWrap::NoWrap => TaffyFlexWrap::NoWrap,
    };
    style.align_items = native
        .align_items
        .map(|v| match v {
            AlignItems::FlexStart => taffy::AlignItems::FLEX_START,
            AlignItems::Center => taffy::AlignItems::CENTER,
            AlignItems::FlexEnd => taffy::AlignItems::FLEX_END,
            AlignItems::Baseline => taffy::AlignItems::BASELINE,
            AlignItems::Stretch => taffy::AlignItems::STRETCH,
        })
        .unwrap_or(taffy::AlignItems::STRETCH);
    style.justify_content = native
        .justify_content
        .map(|v| match v {
            JustifyContent::FlexStart => taffy::JustifyContent::FLEX_START,
            JustifyContent::Center => taffy::JustifyContent::CENTER,
            JustifyContent::FlexEnd => taffy::JustifyContent::FLEX_END,
            JustifyContent::SpaceBetween => taffy::JustifyContent::SPACE_BETWEEN,
            JustifyContent::SpaceAround => taffy::JustifyContent::SPACE_AROUND,
            JustifyContent::SpaceEvenly => taffy::JustifyContent::SPACE_EVENLY,
        })
        .unwrap_or(taffy::JustifyContent::FLEX_START);
}

fn dimension(value: Option<Length>) -> Dimension {
    match value {
        Some(Length::Px(v)) => length(v),
        Some(Length::Percent(v)) => percent(v / 100.0),
        Some(Length::Auto) | None => auto(),
    }
}
fn min_dimension(value: Option<Length>) -> LengthPercentageAuto {
    match value {
        Some(Length::Px(v)) => length(v),
        Some(Length::Percent(v)) => percent(v / 100.0),
        Some(Length::Auto) | None => auto(),
    }
}
fn inset_lpa(values: [Option<Length>; 4]) -> taffy::geometry::Rect<LengthPercentageAuto> {
    let value = |entry| match entry {
        Some(Length::Px(px_value)) => length(px_value),
        Some(Length::Percent(percent_value)) => percent(percent_value / 100.0),
        Some(Length::Auto) | None => auto(),
    };
    taffy::geometry::Rect {
        top: value(values[0]),
        right: value(values[1]),
        bottom: value(values[2]),
        left: value(values[3]),
    }
}

fn edge_lp(v: Edges) -> taffy::geometry::Rect<LengthPercentage> {
    taffy::geometry::Rect {
        top: length(v.top),
        right: length(v.right),
        bottom: length(v.bottom),
        left: length(v.left),
    }
}
fn edge_lpa(v: Edges) -> taffy::geometry::Rect<LengthPercentageAuto> {
    taffy::geometry::Rect {
        top: length(v.top),
        right: length(v.right),
        bottom: length(v.bottom),
        left: length(v.left),
    }
}

fn measure_text(
    measure: &TextMeasure,
    known: taffy::geometry::Size<Option<f32>>,
    available: taffy::geometry::Size<AvailableSpace>,
    engine: &mut crate::text::TextEngine,
) -> taffy::geometry::Size<f32> {
    let max_width = known.width.or(match available.width {
        AvailableSpace::Definite(v) => Some(v),
        _ => None,
    });
    let measured = engine.measure_text(
        &measure.text,
        measure.font_size,
        measure.weight,
        max_width,
        (measure.line_height > 0.0).then_some(measure.line_height),
    );
    taffy::geometry::Size {
        width: known.width.unwrap_or(measured.width),
        height: known.height.unwrap_or(measured.height),
    }
}
fn collect_layout(
    tree: &TaffyTree<Option<TextMeasure>>,
    node: NodeId,
    ids: &HashMap<NodeId, SceneNodeId>,
    origin: Point,
    output: &mut Layout,
) {
    if let Ok(layout) = tree.layout(node) {
        let rect = Rect {
            x: origin.x + layout.location.x,
            y: origin.y + layout.location.y,
            width: layout.size.width,
            height: layout.size.height,
        };
        if rect.width > 0.0
            && rect.height > 0.0
            && let Some(id) = ids.get(&node)
        {
            output.rects.push((*id, rect));
        }
        if let Ok(children) = tree.children(node) {
            for child in children {
                collect_layout(
                    tree,
                    child,
                    ids,
                    Point {
                        x: rect.x,
                        y: rect.y,
                    },
                    output,
                );
            }
        }
    }
}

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
    if node.overflow_y != ayas_style::Overflow::Visible && !children.is_empty() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Size;
    use ayas_core::Node;
    use ayas_style::{StyleEngine, Theme};

    fn rect_by_id(scene: &Scene, layout: &Layout, key: &str) -> Rect {
        let id = scene
            .root
            .children
            .iter()
            .find(|node| node.attrs.get("id").is_some_and(|value| value == key))
            .map(|node| node.id)
            .unwrap_or(crate::SceneNodeId(0));
        layout.get(id).unwrap_or_default()
    }

    #[test]
    fn absolute_children_use_parent_insets_without_affecting_flow_or_hit_testing() {
        let node = Node::element("main")
            .attr_text("class", "flex flex-col")
            .child(
                Node::element("section")
                    .attr_text("id", "parent")
                    .attr_text("class", "relative w-[200px] h-[100px]")
                    .child(
                        Node::element("button")
                            .attr_text("id", "dropdown")
                            .attr_text(
                                "class",
                                "absolute top-full left-0 w-[40px] h-[20px] bg-[#ffffff]",
                            )
                            .build(),
                    )
                    .build(),
            )
            .child(
                Node::element("div")
                    .attr_text("id", "following")
                    .attr_text("class", "ml-[100px] w-[10px] h-[10px]")
                    .build(),
            )
            .build();
        let scene = crate::build_scene(
            &node,
            &StyleEngine::new(Theme::default()),
            Size {
                width: 300.0,
                height: 240.0,
            },
        );
        let layout = layout_scene(&scene);
        let parent = rect_by_id(&scene, &layout, "parent");
        let popup_node = scene.root.children[0].children[0].id;
        let popup = layout.get(popup_node).unwrap_or_default();
        let following = rect_by_id(&scene, &layout, "following");
        assert_eq!(
            (popup.x, popup.y, popup.width, popup.height),
            (parent.x, parent.bottom(), 40.0, 20.0)
        );
        assert_eq!(following.y, parent.bottom());
        assert_eq!(
            crate::interact::hit_test(
                &scene,
                &layout,
                Point {
                    x: popup.x + 2.0,
                    y: popup.y + 2.0
                }
            ),
            Some(popup_node)
        );
    }

    #[test]
    fn percent_insets_resolve_against_the_positioned_parent() {
        let percent = Node::element("main")
            .child(
                Node::element("div")
                    .attr_text("class", "relative w-[200px] h-[100px]")
                    .child(
                        Node::element("div")
                            .attr_text("id", "percent")
                            .attr_text("class", "absolute top-[50%] left-[25%] w-[10px] h-[10px]")
                            .build(),
                    )
                    .build(),
            )
            .build();
        let scene = crate::build_scene(
            &percent,
            &StyleEngine::new(Theme::default()),
            Size {
                width: 240.0,
                height: 140.0,
            },
        );
        let layout = layout_scene(&scene);
        let child = layout
            .get(scene.root.children[0].children[0].id)
            .unwrap_or_default();
        let parent = layout.get(scene.root.children[0].id).unwrap_or_default();
        assert_eq!((child.x, child.y), (parent.x + 50.0, parent.y + 50.0));
    }

    #[test]
    fn lays_out_a_padded_column_and_builds_positioned_text_ops() {
        let node = Node::element("main")
            .attr_text("class", "flex flex-col gap-2 p-4")
            .child(
                Node::element("p")
                    .attr_text("class", "text-lg")
                    .child("A measured line of text")
                    .build(),
            )
            .build();
        let scene = crate::build_scene(
            &node,
            &StyleEngine::new(Theme::default()),
            Size {
                width: 240.0,
                height: 160.0,
            },
        );
        let layout = layout_scene(&scene);
        let root = layout.get(scene.root.id).unwrap_or_default();
        assert!(layout.get(scene.root.id).is_some());
        assert_eq!((root.x, root.y, root.width), (0.0, 0.0, 240.0));
        assert!(layout.rects.len() >= 3);
        let list = build_display_list(&scene, &layout);
        assert!(list.ops.iter().any(
            |op| matches!(op, Op::TextRun { text_preview, font, glyphs, .. }
                if text_preview == "A measured line of text" && !glyphs.is_empty()
                    && layout.fonts.fonts.iter().any(|entry| entry.id == *font))
        ));
        insta::assert_debug_snapshot!(layout.rects);
    }
}
