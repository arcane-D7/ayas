use std::fmt;

/// Errors from adapter, device, surface, or texture readback setup.
#[derive(Debug)]
pub enum GpuError {
    /// No adapter matched the requested backends.
    NoAdapter(String),
    /// Device creation failed.
    Device(String),
    /// Surface creation failed.
    Surface(String),
    /// Texture readback failed.
    Readback(String),
    /// Requested dimensions or feature are unsupported.
    Unsupported(String),
}

impl fmt::Display for GpuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoAdapter(message) => write!(f, "no GPU adapter: {message}"),
            Self::Device(message) => write!(f, "GPU device error: {message}"),
            Self::Surface(message) => write!(f, "GPU surface error: {message}"),
            Self::Readback(message) => write!(f, "GPU readback error: {message}"),
            Self::Unsupported(message) => write!(f, "unsupported GPU request: {message}"),
        }
    }
}

impl std::error::Error for GpuError {}

/// Device and queue acquired from a headless adapter.
pub struct GpuContext {
    /// Wgpu adapter for device metadata and surface compatibility.
    pub adapter: wgpu::Adapter,
    /// Device used to create resources and command buffers.
    pub device: wgpu::Device,
    /// Queue used to submit work and upload data.
    pub queue: wgpu::Queue,
    /// Human-readable adapter information.
    pub adapter_info: wgpu::AdapterInfo,
}

/// Builds the wgpu instance descriptor used by the GPU context and surfaces.
///
/// The iOS Simulator Metal device has no indirect command buffers and the
/// wgpu-hal feature probe aborts on it; strict compliance disables that path.
pub(crate) fn instance_descriptor() -> wgpu::InstanceDescriptor {
    #[cfg(all(target_os = "ios", target_abi = "sim"))]
    {
        let mut descriptor = wgpu::InstanceDescriptor::new_without_display_handle();
        descriptor.flags |= wgpu::InstanceFlags::STRICT_WEBGPU_COMPLIANCE;
        return descriptor;
    }
    #[cfg(not(all(target_os = "ios", target_abi = "sim")))]
    {
        wgpu::InstanceDescriptor::new_without_display_handle()
    }
}

impl GpuContext {
    /// Selects a headless adapter and requests a default-feature device using wgpu 31.
    pub fn headless() -> Result<Self, GpuError> {
        pollster::block_on(Self::headless_async())
    }

    async fn headless_async() -> Result<Self, GpuError> {
        let instance = wgpu::Instance::new(instance_descriptor());
        let options = headless_adapter_options();
        let adapter = instance
            .request_adapter(&options)
            .await
            .map_err(|error| GpuError::NoAdapter(format!("Vulkan/GL/WebGPU tried: {error}")))?;
        let adapter_info = adapter.get_info();
        let descriptor = wgpu::DeviceDescriptor {
            required_limits: adapter.limits(),
            ..Default::default()
        };
        let (device, queue) = adapter
            .request_device(&descriptor)
            .await
            .map_err(|error| GpuError::Device(error.to_string()))?;
        Ok(Self {
            adapter,
            device,
            queue,
            adapter_info,
        })
    }
}

/// Returns the adapter options used by [`GpuContext::headless`].
pub fn headless_adapter_options() -> wgpu::RequestAdapterOptions<'static, 'static> {
    wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: false,
        compatible_surface: None,
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display_is_descriptive() {
        assert!(
            GpuError::NoAdapter("none".into())
                .to_string()
                .contains("none")
        );
        assert!(
            GpuError::Readback("map".into())
                .to_string()
                .contains("readback")
        );
    }
}
