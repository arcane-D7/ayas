//! Wgpu surface setup and presentation for native windows.

use std::sync::Arc;

use crate::{GpuContext, GpuError};

/// Chooses a preferred sRGB surface format, falling back to the first advertised format.
fn select_surface_format(formats: &[wgpu::TextureFormat]) -> Option<wgpu::TextureFormat> {
    let preferred = [
        wgpu::TextureFormat::Rgba8UnormSrgb,
        wgpu::TextureFormat::Bgra8UnormSrgb,
    ];
    preferred
        .iter()
        .find(|format| formats.contains(format))
        .copied()
        .or_else(|| formats.iter().copied().find(is_srgb_format))
        .or_else(|| formats.first().copied())
}

fn is_srgb_format(format: &wgpu::TextureFormat) -> bool {
    matches!(
        format,
        wgpu::TextureFormat::Rgba8UnormSrgb | wgpu::TextureFormat::Bgra8UnormSrgb
    )
}

/// Surface-backed GPU resources for a native window.
pub struct SurfaceContext {
    /// Device and queue used by the renderer.
    pub gpu: GpuContext,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
}

/// Acquired drawable frame and its presentation handle.
pub struct SurfaceFrame {
    /// Texture view for rendering this frame.
    pub view: wgpu::TextureView,
    frame: wgpu::SurfaceTexture,
    queue: wgpu::Queue,
}

impl SurfaceFrame {
    /// Presents the rendered frame to the window.
    pub fn present(self) {
        self.queue.present(self.frame);
    }
}

impl SurfaceContext {
    /// Creates a surface and a compatible low-power device for an owned window.
    pub fn new<W>(window: Arc<W>) -> Result<Self, GpuError>
    where
        W: wgpu::rwh::HasWindowHandle + wgpu::rwh::HasDisplayHandle + Send + Sync + 'static,
    {
        pollster::block_on(Self::new_async(window))
    }

    async fn new_async<W>(window: Arc<W>) -> Result<Self, GpuError>
    where
        W: wgpu::rwh::HasWindowHandle + wgpu::rwh::HasDisplayHandle + Send + Sync + 'static,
    {
        let mut instance_descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        // The iOS Simulator Metal device lacks indirect command buffers and the
        // wgpu-hal probe aborts on it; strict compliance disables the ICB path.
        #[cfg(all(target_os = "ios", target_abi = "sim"))]
        {
            instance_descriptor.flags |= wgpu::InstanceFlags::STRICT_WEBGPU_COMPLIANCE;
        }
        let instance = wgpu::Instance::new(instance_descriptor);
        let surface = instance
            .create_surface(window)
            .map_err(|error| GpuError::Surface(error.to_string()))?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::LowPower,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|error| GpuError::NoAdapter(error.to_string()))?;
        let capabilities = surface.get_capabilities(&adapter);
        eprintln!("surface capabilities formats: {:?}", capabilities.formats);
        let format = select_surface_format(&capabilities.formats)
            .ok_or_else(|| GpuError::Unsupported("surface has no formats".into()))?;
        eprintln!("surface chosen format: {format:?}");
        let alpha_mode = capabilities
            .alpha_modes
            .first()
            .copied()
            .ok_or_else(|| GpuError::Unsupported("surface has no alpha modes".into()))?;
        let info = adapter.get_info();
        let descriptor = wgpu::DeviceDescriptor {
            required_limits: adapter.limits(),
            ..Default::default()
        };
        let (device, queue) = adapter
            .request_device(&descriptor)
            .await
            .map_err(|error| GpuError::Device(error.to_string()))?;
        let mut config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width: 1,
            height: 1,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        config.width = 1;
        config.height = 1;
        surface.configure(&device, &config);
        Ok(Self {
            gpu: GpuContext {
                adapter,
                device,
                queue,
                adapter_info: info,
            },
            surface,
            config,
        })
    }

    /// Returns the configured surface format.
    pub fn format(&self) -> wgpu::TextureFormat {
        self.config.format
    }

    /// Returns the configured physical size.
    pub fn size(&self) -> (u32, u32) {
        (self.config.width, self.config.height)
    }

    /// Resizes the surface, clamping each dimension to at least one pixel.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width.max(1);
        self.config.height = height.max(1);
        self.surface.configure(&self.gpu.device, &self.config);
    }

    /// Acquires a frame. Lost and outdated surfaces are reconfigured for retry.
    pub fn acquire(&mut self) -> Result<SurfaceFrame, GpuError> {
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => {
                let view = frame.texture.create_view(&Default::default());
                Ok(SurfaceFrame {
                    view,
                    frame,
                    queue: self.gpu.queue.clone(),
                })
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.gpu.device, &self.config);
                Err(GpuError::Surface(
                    "surface reconfigured after Lost/Outdated; retry frame".into(),
                ))
            }
            wgpu::CurrentSurfaceTexture::Timeout | wgpu::CurrentSurfaceTexture::Occluded => Err(
                GpuError::Surface("surface frame temporarily unavailable".into()),
            ),
            wgpu::CurrentSurfaceTexture::Validation => {
                Err(GpuError::Surface("surface validation error".into()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::select_surface_format;

    #[test]
    fn prefers_supported_rgba_then_bgra_srgb_formats() {
        let formats = [
            wgpu::TextureFormat::Bgra8UnormSrgb,
            wgpu::TextureFormat::Rgba8UnormSrgb,
        ];
        assert_eq!(
            select_surface_format(&formats),
            Some(wgpu::TextureFormat::Rgba8UnormSrgb)
        );
    }

    #[test]
    fn falls_back_to_advertised_format_when_no_srgb_exists() {
        assert_eq!(
            select_surface_format(&[wgpu::TextureFormat::Bgra8Unorm]),
            Some(wgpu::TextureFormat::Bgra8Unorm)
        );
    }
}
