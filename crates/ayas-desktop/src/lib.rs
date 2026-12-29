#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Winit 0.30 host that lays out and renders Ayas scene trees.

/// Scene accessibility tree mapping to AccessKit.
pub mod accessibility;
/// Pure focus traversal and activation state.
pub mod focus;
mod host;
/// Pure mapping from winit window events to Ayas events.
pub mod input;
mod platform;
/// UTF-8 safe editable text buffer with selection and IME support.
pub mod text_edit;

pub use host::{Desktop, DesktopError, DesktopOptions, run, run_with_options};
/// Desktop platform service implementation.
pub use platform::DesktopPlatform;

use ayas_core::{Event, Node};

/// Application contract for the desktop event and redraw loop.
///
/// `render` is called at startup, after input events, and for each redraw. Keep
/// application state in this value or in reactive/fiber signals.
pub trait DesktopApp: 'static {
    /// Produces the current root node for layout and rendering.
    fn render(&mut self) -> Node;
    /// Receives the resolved scene after each render, for mapping app ids to scene ids.
    fn on_scene(&mut self, _scene: &ayas_scene::Scene) {}
    /// Receives mapped native input before the next redraw.
    fn on_event(&mut self, _event: &Event) {}
    /// Receives changes to keyboard focus.
    fn on_focus(&mut self, _focus: Option<ayas_scene::SceneNodeId>) {}
    /// Receives input targeted to a scene node, forwarding to `on_event` by default.
    fn on_node_event(&mut self, _node: ayas_scene::SceneNodeId, event: &Event) {
        self.on_event(event);
    }
}
