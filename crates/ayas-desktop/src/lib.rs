#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Winit 0.30 host that lays out and renders Ayas scene trees.

mod host;
/// Pure mapping from winit window events to Ayas events.
pub mod input;
mod platform;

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
    /// Receives mapped native input before the next redraw.
    fn on_event(&mut self, _event: &Event) {}
}
