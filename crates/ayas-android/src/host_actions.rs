//! Routes AccessKit and keyboard-dismiss actions into native apps.

use crate::{AndroidPlatform, a11y::A11yBridge};
use ayas_native::{
    NativeApp,
    focus::{FocusAction, FocusManager},
};
use ayas_scene::{SceneNodeId, a11y::SceneA11yNode};

pub(crate) fn find_a11y(tree: &SceneA11yNode, id: SceneNodeId) -> Option<&SceneA11yNode> {
    if tree.id == id {
        return Some(tree);
    }
    tree.children.iter().find_map(|child| find_a11y(child, id))
}

pub(crate) fn apply<A: NativeApp>(
    bridge: &A11yBridge,
    focus: &mut FocusManager,
    app: &mut A,
    tree: &Option<SceneA11yNode>,
    dirty: &mut bool,
) {
    for request in bridge.drain() {
        let id = SceneNodeId(request.target_node.0);
        log::info!("android_a11y: action={:?}", request.action);
        match (request.action, request.data) {
            (accesskit::Action::Focus, _) => {
                if let FocusAction::Changed(next) = focus.focus_if_focusable(id) {
                    app.on_focus(next);
                }
            }
            (accesskit::Action::Blur, _) => {
                focus.focus(None);
                app.on_focus(None);
            }
            (accesskit::Action::Click, _) => {
                if let Some(node) = tree.as_ref().and_then(|root| find_a11y(root, id)) {
                    let event = ayas_core::Event::with_payload(
                        "click",
                        ayas_core::EventPayload::Pointer {
                            x: f64::from(node.bounds.x + node.bounds.width / 2.0),
                            y: f64::from(node.bounds.y + node.bounds.height / 2.0),
                            button: 0,
                        },
                    );
                    app.on_node_event(id, &event);
                }
            }
            (accesskit::Action::SetValue, Some(accesskit::ActionData::Value(value))) => {
                app.on_node_value(id, &value);
            }
            _ => {}
        }
        *dirty = true;
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn observe_ime_back<A: NativeApp>(
    platform: &AndroidPlatform,
    soft_input: bool,
    observed: &mut bool,
    focus: &mut FocusManager,
    app: &mut A,
    dirty: &mut bool,
) {
    if !soft_input {
        *observed = false;
        return;
    }
    if platform.ime_visible() {
        *observed = true;
    } else if *observed {
        if app.on_back() {
            log::info!("android_back: handled");
            focus.focus(None);
            app.on_focus(None);
            *dirty = true;
        }
        *observed = false;
    }
}
