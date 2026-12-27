//! Unstyled, accessible Ayas primitives with reactive state.
//!
//! ```
//! use ayas_primitives::dialog::Dialog;
//! use ayas_reactive::{Owner, signal};
//! use ayas_core::Node;
//!
//! let owner = Owner::new();
//! owner.with(|| {
//!     let dialog = Dialog::new(signal(false));
//!     let trigger = dialog.trigger(Node::text("Open"));
//!     assert!(matches!(trigger.data(), ayas_core::NodeData::Element { .. }));
//! });
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// Dialog primitive with reactive open state.
pub mod dialog;
/// Menu primitive with reactive open state.
pub mod menu;
