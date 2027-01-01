#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Headless scene geometry, display operations, stable hashing, and damage tracking.

/// Scene accessibility tree from semantics and layout.
pub mod a11y;
/// Display-list damage calculation.
pub mod diff;
/// Display-list operations and deterministic hashing.
pub mod display;
mod display_scale;
/// Geometry primitives used by scene operations.
pub mod geometry;
/// Hit testing and focus traversal.
pub mod interact;
/// Taffy layout and absolute scene bounds.
pub mod layout;
mod layout_paint;
/// Scroll range, ancestor lookup, and visibility helpers.
pub mod scroll;
/// Scene text shaping and font catalog.
pub mod text;
/// Scene tree construction from core nodes.
pub mod tree;

/// Style crate color used directly by scene operations.
pub use ayas_style::Color;
/// Style crate corner radii used directly by scene operations.
pub use ayas_style::Corners;
/// Style crate edge values shared by scene layout APIs.
pub use ayas_style::Edges;
pub use diff::{Damage, diff, diff_in};
pub use display::{Decoration, DisplayList, Op, SceneNodeId};
pub use geometry::{Point, Rect, Size};
pub use layout::{Layout, layout_scene};
pub use layout_paint::build_display_list;
pub use tree::{Scene, SceneNode, build_scene};
