#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! Headless wgpu rendering for Ayas scene display lists.

/// CPU glyph atlas and swash rasterizer.
pub mod atlas;
/// GPU context creation and adapter metadata.
pub mod context;
/// Persistent frame render target.
pub mod frame;
/// Validated image source store and checksums.
pub mod image;
/// Rounded-rectangle pipeline instance representation.
pub mod pipeline;
/// CPU-side display-list clipping and batch planning.
pub mod plan;
/// GPU display-list renderer.
pub mod render;
/// Native window surface setup and presentation.
pub mod surface;
/// Offscreen color target and readback helpers.
pub mod target;
/// Textured glyph pipeline and glyph quad construction.
pub mod text;

pub use surface::{SurfaceContext, SurfaceFrame};

pub use context::{GpuContext, GpuError};
pub use frame::FrameTarget;
pub use plan::{DrawBatch, SkipReason, plan_batches};
pub use render::{RenderStats, Renderer};
