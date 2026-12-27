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
/// Disclosure primitive with reactive open state.
pub mod disclosure;
/// Menu primitive with reactive open state.
pub mod menu;
/// Tabs primitive with reactive selected state.
pub mod tabs;
/// Tooltip primitive with reactive open state.
pub mod tooltip;
