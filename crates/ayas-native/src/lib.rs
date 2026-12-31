//! Shared platform-neutral logic for native Ayas hosts.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// Maps native scene accessibility to AccessKit.
pub mod accessibility;
/// Pure focus traversal and activation state.
pub mod focus;
/// Damage-to-surface rendering decisions and scaling.
pub mod host_damage;
/// Persistent frame rendering and surface presentation.
pub mod host_render;
/// Pure menu models and keyboard/pointer state transitions.
pub mod menu;
/// Paint-only host decorations.
pub mod overlay;
/// Application-level keyboard shortcut parsing and matching.
pub mod shortcut;
/// UTF-8 safe editable text buffer with selection and IME support.
pub mod text_edit;

use ayas_core::{Event, Node};
use shortcut::ShortcutBinding;

/// Platform-neutral contract implemented by applications hosted natively.
///
/// `render` runs at startup, after input events, and for each redraw. Keep
/// application state in this value or in reactive/fiber signals. Event, focus,
/// shortcut, and accessibility value hooks are shared by all native hosts.
pub trait NativeApp: 'static {
    /// Produces the current root node for layout and rendering.
    fn render(&mut self) -> Node;
    /// Receives statistics for the work that produced each presented frame.
    /// Cached presentations report `damage_rects = 0` and `full_redraw = false`;
    /// their layer counters are zero because no render work was performed.
    fn on_frame_stats(&mut self, _stats: &ayas_gpu::RenderStats) {}
    /// Receives the resolved scene after each render, for mapping app ids to scene ids.
    fn on_scene(&mut self, _scene: &ayas_scene::Scene) {}
    /// Receives the resolved scene and layout before app decorations are collected.
    /// The host calls `on_scene` first, then `on_layout`, so layout consumers can use
    /// scene ids discovered in the same redraw.
    fn on_layout(&mut self, _scene: &ayas_scene::Scene, _layout: &ayas_scene::Layout) {}
    /// Returns paint-only overlays, appended above scene content and the focus ring.
    fn decorations(&self) -> Vec<ayas_scene::Decoration> {
        Vec::new()
    }
    /// Receives mapped native input before the next redraw.
    fn on_event(&mut self, _event: &Event) {}
    /// Returns app-level keyboard shortcut bindings.
    fn shortcuts(&self) -> Vec<ShortcutBinding> {
        Vec::new()
    }
    /// Handles a matched app-level shortcut and reports whether it consumed the key.
    fn on_shortcut(&mut self, _id: &str) -> bool {
        false
    }
    /// Applies a value requested by an accessibility client.
    fn on_node_value(&mut self, _node: ayas_scene::SceneNodeId, _value: &str) -> bool {
        false
    }
    /// Receives changes to keyboard focus.
    fn on_focus(&mut self, _focus: Option<ayas_scene::SceneNodeId>) {}
    /// Returns one pending node id that the host should focus after the next update.
    /// The request is consumed when returned, and is ignored if the node is not focusable.
    fn take_focus_request(&mut self) -> Option<ayas_scene::SceneNodeId> {
        None
    }
    /// Receives input targeted to a scene node, forwarding to `on_event` by default.
    fn on_node_event(&mut self, _node: ayas_scene::SceneNodeId, event: &Event) {
        self.on_event(event);
    }
}
