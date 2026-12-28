#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Headless scene geometry, display operations, stable hashing, and damage tracking.

/// Display-list damage calculation.
pub mod diff;
/// Display-list operations and deterministic hashing.
pub mod display;
/// Geometry primitives used by scene operations.
pub mod geometry;

/// Style crate color used directly by scene operations.
pub use ayas_style::Color;
/// Style crate corner radii used directly by scene operations.
pub use ayas_style::Corners;
/// Style crate edge values shared by scene layout APIs.
pub use ayas_style::Edges;
pub use diff::{Damage, diff, diff_in};
pub use display::{DisplayList, Op, SceneNodeId};
pub use geometry::{Point, Rect, Size};
