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
use ayas_platform::PlatformChange;
use shortcut::ShortcutBinding;

#[cfg(test)]
mod contract_tests;

/// Platform-neutral state exported by an active text editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextImeState {
    /// Committed text currently shown by the editor.
    pub text: String,
    /// Selection endpoints as Unicode scalar-value indices.
    pub selection: (usize, usize),
    /// Optional composing range as Unicode scalar-value indices.
    pub composition: Option<(usize, usize)>,
}

/// Platform-neutral contract implemented by applications hosted natively.
///
/// `render` runs at startup, after input events, and for each redraw. Keep
/// application state in this value or in reactive/fiber signals. Event, focus,
/// shortcut, and accessibility value hooks are shared by all native hosts.
pub trait NativeApp: 'static {
    /// Receives platform changes such as theme, safe-area and keyboard-height updates.
    fn on_platform_change(&mut self, _change: PlatformChange) {}
    /// Called when the host pauses or backgrounds the application. Hosts should call
    /// this for Android pause/stop, iOS background transitions, desktop close/reopen,
    /// and equivalent web page lifecycle transitions when lifecycle wiring is available.
    fn on_pause(&mut self) {}
    /// Called when the host resumes the application.
    fn on_resume(&mut self) {}
    /// Called when the application becomes visible or hidden.
    fn on_visibility(&mut self, _visible: bool) {}
    /// Version of the opaque format returned by [`Self::on_save_state`].
    fn state_format_version(&self) -> u32 {
        1
    }
    /// Saves opaque application state during host lifecycle transitions.
    fn on_save_state(&mut self) -> Option<Vec<u8>> {
        None
    }
    /// Restores opaque application state and reports whether the format was accepted.
    fn on_restore_state(&mut self, _state: &[u8]) -> bool {
        false
    }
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
    /// Whether the focused control requests the platform soft keyboard.
    fn wants_soft_input(&self) -> bool {
        false
    }
    /// Receives the writable application data directory once during host startup.
    fn on_data_dir(&mut self, _path: &std::path::Path) {}
    /// Returns platform-neutral text and character-indexed selection/composition state for a focused editor.
    fn text_input_state(&self) -> Option<TextImeState> {
        None
    }
    /// Handles a system back action. Return true when the app consumes it.
    fn on_back(&mut self) -> bool {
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
