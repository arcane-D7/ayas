//! Persistent render texture for incremental frame rendering.

use crate::{GpuError, target::OffscreenTarget};

/// Persistent color target used as the backing store for damaged frames.
pub struct FrameTarget {
    target: OffscreenTarget,
}

impl FrameTarget {
    /// Creates a frame target compatible with the renderer's output format.
    pub fn new(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> Result<Self, GpuError> {
        Ok(Self {
            target: OffscreenTarget::with_format(device, width, height, format)?,
        })
    }

    /// Recreates backing storage when dimensions change and reports whether it changed.
    pub fn resize(
        &mut self,
        device: &wgpu::Device,
        width: u32,
        height: u32,
    ) -> Result<bool, GpuError> {
        if [self.target.width, self.target.height] == [width, height] {
            return Ok(false);
        }
        self.target = OffscreenTarget::with_format(device, width, height, self.target.format)?;
        Ok(true)
    }

    /// Frame width in physical pixels.
    pub fn width(&self) -> u32 {
        self.target.width
    }

    /// Frame height in physical pixels.
    pub fn height(&self) -> u32 {
        self.target.height
    }

    /// Texture format of the persistent frame.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.target.format
    }

    /// View used as the rendering attachment.
    pub fn view(&self) -> &wgpu::TextureView {
        &self.target.view
    }

    /// Read pixels as tightly packed RGBA8, converting BGRA storage when needed.
    pub fn read_rgba(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<Vec<u8>, GpuError> {
        self.target.read_rgba(device, queue)
    }
}
