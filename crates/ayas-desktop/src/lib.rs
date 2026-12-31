#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Winit 0.30 host that lays out and renders Ayas scene trees.

/// Scene accessibility tree mapping to AccessKit.
pub use ayas_native::accessibility;
/// Pure focus traversal and activation state.
pub use ayas_native::focus;
mod host;
/// Pure mapping from winit window events to Ayas events.
pub mod input;
/// Pure menu models and keyboard/pointer state transitions.
pub use ayas_native::menu;
/// Paint-only host decorations, which do not participate in layout or hit testing.
pub use ayas_native::overlay;
mod platform;
/// Application-level keyboard shortcut parsing and matching.
pub use ayas_native::shortcut;
/// UTF-8 safe editable text buffer with selection and IME support.
pub use ayas_native::text_edit;

/// Shared platform-neutral native application contract.
pub use ayas_native::NativeApp as DesktopApp;
pub use host::{Desktop, DesktopError, DesktopOptions, run, run_with_options};
/// Native desktop handles exposed through the platform service.
pub use platform::DesktopHandles;
pub use platform::DesktopPlatform;
/// Validates URL schemes accepted by the desktop opener.
pub use platform::validate_open_url;

/// Desktop-only service hook for applications that need native platform APIs.
pub trait DesktopPlatformApp {
    /// Receives the native desktop platform service after host initialization.
    fn on_platform(&mut self, _platform: DesktopPlatform) {}
}
