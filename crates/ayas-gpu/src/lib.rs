#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Headless wgpu rendering for Ayas scene display lists.

/// GPU context creation and adapter metadata.
pub mod context;
/// Rounded-rectangle pipeline instance representation.
pub mod pipeline;
/// CPU-side display-list clipping and batch planning.
pub mod plan;
/// GPU display-list renderer.
pub mod render;
/// Offscreen color target and readback helpers.
pub mod target;

pub use context::{GpuContext, GpuError};
pub use plan::{DrawBatch, SkipReason, plan_batches};
pub use render::{RenderStats, Renderer};
