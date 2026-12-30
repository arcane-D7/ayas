//! Small host dispatch and accessibility helpers.

use crate::DesktopApp;
use ayas_scene::{Layout, Point, Scene, SceneNodeId, a11y::SceneA11yNode, interact::hit_test};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum AccessibilityAction {
    Focus,
    Click,
    SetValue(String),
}

pub(super) fn accessibility_action_kind(
    action: accesskit::Action,
    data: Option<accesskit::ActionData>,
) -> Option<AccessibilityAction> {
    match action {
        accesskit::Action::Focus => Some(AccessibilityAction::Focus),
        accesskit::Action::Click => Some(AccessibilityAction::Click),
        accesskit::Action::SetValue => match data {
            Some(accesskit::ActionData::Value(value)) => {
                Some(AccessibilityAction::SetValue(value.into()))
            }
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn accessibility_bus_available() -> bool {
    #[cfg(target_os = "linux")]
    {
        std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some()
    }
    #[cfg(not(target_os = "linux"))]
    {
        true
    }
}

pub(super) fn dispatch_scroll<A: DesktopApp>(
    app: &mut A,
    scene: &Option<Scene>,
    layout: &Option<Layout>,
    event: &ayas_core::Event,
) -> bool {
    let (Some(scene), Some(layout), ayas_core::EventPayload::Scroll { x, y, .. }) =
        (scene, layout, event.payload())
    else {
        return false;
    };
    let target = hit_test(
        scene,
        layout,
        Point {
            x: *x as f32,
            y: *y as f32,
        },
    );
    if let Some(scroll) = target.and_then(|id| ayas_scene::scroll::scroll_ancestor(scene, id)) {
        app.on_node_event(scroll, event);
    }
    true
}

pub(super) fn find_a11y(node: &SceneA11yNode, id: SceneNodeId) -> Option<&SceneA11yNode> {
    if node.id == id {
        return Some(node);
    }
    node.children.iter().find_map(|child| find_a11y(child, id))
}
