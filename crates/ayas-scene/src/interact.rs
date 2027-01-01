//! Hit testing and keyboard focus traversal.
use crate::{Layout, Point, Rect, Scene, SceneNode, SceneNodeId};
use ayas_style::Overflow;

/// Return the deepest last-painted visible node containing `point`.
/// Outside the viewport returns `None`; empty space inside root returns root.
pub fn hit_test(scene: &Scene, layout: &Layout, point: Point) -> Option<SceneNodeId> {
    if point.x < 0.0
        || point.y < 0.0
        || point.x > scene.viewport.width
        || point.y > scene.viewport.height
    {
        return None;
    }
    hit_node(&scene.root, layout, point, 0.0, None).or(Some(scene.root.id))
}
fn hit_node(
    node: &SceneNode,
    layout: &Layout,
    point: Point,
    offset: f32,
    clip: Option<Rect>,
) -> Option<SceneNodeId> {
    let rect = layout.get(node.id)?;
    if clip.is_some_and(|bounds| !bounds.contains(point))
        || hidden(node)
        || (node.text.is_some() && node.tag.is_none())
        || rect.area() <= 0.0
    {
        return None;
    }
    let visible = Rect {
        y: rect.y - offset,
        ..rect
    };
    let inside = visible.contains(point);
    let next_clip = if node.overflow_y == Overflow::Visible {
        clip
    } else {
        Some(clip.map_or(visible, |outer| {
            outer.intersection(visible).unwrap_or(Rect {
                x: outer.x,
                y: outer.y,
                width: 0.0,
                height: 0.0,
            })
        }))
    };
    let next_offset = offset
        + if node.overflow_y == Overflow::Scroll {
            node.scroll_offset
        } else {
            0.0
        };
    for child in node.children.iter().rev() {
        if let Some(id) = hit_node(child, layout, point, next_offset, next_clip) {
            return Some(id);
        }
    }
    if inside { Some(node.id) } else { None }
}

/// Return focusable nodes in positive-tabindex order then document order.
pub fn focus_order(scene: &Scene, layout: &Layout) -> Vec<SceneNodeId> {
    let mut positive = Vec::new();
    let mut normal = Vec::new();
    collect_focus(&scene.root, layout, &mut positive, &mut normal);
    positive.sort_by_key(|(index, order, _)| (*index, *order));
    positive
        .into_iter()
        .map(|(_, _, id)| id)
        .chain(normal)
        .collect()
}
fn collect_focus(
    node: &SceneNode,
    layout: &Layout,
    positive: &mut Vec<(i32, usize, SceneNodeId)>,
    normal: &mut Vec<SceneNodeId>,
) {
    fn walk(
        node: &SceneNode,
        layout: &Layout,
        positive: &mut Vec<(i32, usize, SceneNodeId)>,
        normal: &mut Vec<SceneNodeId>,
        order: &mut usize,
    ) {
        if hidden(node) || layout.get(node.id).is_none() {
            return;
        }
        let current = *order;
        *order += 1;
        let tag = node.tag.as_deref().unwrap_or("");
        let tabindex = node
            .attrs
            .get("tabindex")
            .and_then(|v| v.parse::<i32>().ok());
        let interactive = matches!(tag, "button" | "input" | "select" | "textarea")
            || (tag == "a" && node.attrs.contains_key("href"));
        if tabindex.is_some_and(|v| v >= 0) || (tabindex.is_none() && interactive) {
            if let Some(v) = tabindex.filter(|v| *v > 0) {
                positive.push((v, current, node.id));
            } else {
                normal.push(node.id);
            }
        }
        for child in &node.children {
            walk(child, layout, positive, normal, order);
        }
    }
    walk(node, layout, positive, normal, &mut 0);
}

/// Move to the next focus target, wrapping in either direction.
pub fn next_focus(
    order: &[SceneNodeId],
    current: Option<SceneNodeId>,
    backwards: bool,
) -> Option<SceneNodeId> {
    if order.is_empty() {
        return None;
    }
    let index = current.and_then(|id| order.iter().position(|candidate| *candidate == id));
    Some(match (index, backwards) {
        (Some(0), true) | (None, true) => *order.last()?,
        (Some(i), true) => order[i - 1],
        (Some(i), false) if i + 1 < order.len() => order[i + 1],
        _ => order[0],
    })
}
fn hidden(node: &SceneNode) -> bool {
    node.attrs
        .get("aria-hidden")
        .is_some_and(|v| v.eq_ignore_ascii_case("true"))
        || node.attrs.contains_key("hidden")
        || node.style.display == Some(ayas_style::Display::None)
}
