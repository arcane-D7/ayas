//! Scroll range, ancestor lookup, and visibility helpers.

use crate::{Layout, Scene, SceneNode, SceneNodeId};
use ayas_style::Overflow;

/// Find the nearest scrollable ancestor, including `node` itself.
pub fn scroll_ancestor(scene: &Scene, node: SceneNodeId) -> Option<SceneNodeId> {
    fn walk(
        current: &SceneNode,
        target: SceneNodeId,
        parent: Option<SceneNodeId>,
    ) -> Option<SceneNodeId> {
        let nearest = if current.overflow_y == Overflow::Scroll {
            Some(current.id)
        } else {
            parent
        };
        if current.id == target {
            return nearest;
        }
        current
            .children
            .iter()
            .find_map(|child| walk(child, target, nearest))
    }
    walk(&scene.root, node, None)
}

/// Return content height, viewport height, and maximum scroll offset.
pub fn content_extent(scene: &Scene, layout: &Layout, container: SceneNodeId) -> (f32, f32, f32) {
    let Some(node) = find(&scene.root, container) else {
        return (0.0, 0.0, 0.0);
    };
    let Some(bounds) = layout.get(container) else {
        return (0.0, 0.0, 0.0);
    };
    let bottom = node
        .children
        .iter()
        .filter_map(|child| layout.get(child.id))
        .map(|rect| rect.bottom())
        .fold(bounds.y, f32::max);
    let viewport = bounds.height.max(0.0);
    let height = (bottom - bounds.y).max(viewport);
    (height, viewport, (height - viewport).max(0.0))
}

/// Clamp a scroll offset to a finite nonnegative range.
pub fn clamp_scroll(offset: f32, max_offset: f32) -> f32 {
    if offset.is_finite() && max_offset.is_finite() {
        offset.clamp(0.0, max_offset.max(0.0))
    } else {
        0.0
    }
}

/// Choose the smallest offset change that makes an item visible in its viewport.
pub fn scroll_into_view(
    current_offset: f32,
    max_offset: f32,
    viewport_height: f32,
    item_top_rel: f32,
    item_bottom_rel: f32,
) -> f32 {
    let current = clamp_scroll(current_offset, max_offset);
    let wanted = if item_top_rel < current {
        item_top_rel
    } else if item_bottom_rel > current + viewport_height {
        item_bottom_rel - viewport_height
    } else {
        current
    };
    clamp_scroll(wanted, max_offset)
}

fn find(node: &SceneNode, id: SceneNodeId) -> Option<&SceneNode> {
    if node.id == id {
        return Some(node);
    }
    node.children.iter().find_map(|child| find(child, id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visibility_adjustment_and_clamping() {
        assert_eq!(scroll_into_view(0.0, 200.0, 100.0, 130.0, 150.0), 50.0);
        assert_eq!(scroll_into_view(40.0, 200.0, 100.0, 20.0, 30.0), 20.0);
        assert_eq!(scroll_into_view(40.0, 200.0, 100.0, 60.0, 80.0), 40.0);
        assert_eq!(clamp_scroll(500.0, 100.0), 100.0);
    }
}
