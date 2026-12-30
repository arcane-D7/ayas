use crate::GpuError;

/// Rgba8UnormSrgb offscreen render target.
pub struct OffscreenTarget {
    /// Target width in pixels.
    pub width: u32,
    /// Target height in pixels.
    pub height: u32,
    /// Renderable texture view.
    pub view: wgpu::TextureView,
    /// Storage format used by this target.
    pub format: wgpu::TextureFormat,
    texture: wgpu::Texture,
}

impl OffscreenTarget {
    /// Creates a non-zero sRGB texture with render and copy usage.
    pub fn new(device: &wgpu::Device, width: u32, height: u32) -> Result<Self, GpuError> {
        Self::with_format(device, width, height, wgpu::TextureFormat::Rgba8UnormSrgb)
    }

    /// Creates an offscreen texture in the requested color format.
    pub fn with_format(
        device: &wgpu::Device,
        width: u32,
        height: u32,
        format: wgpu::TextureFormat,
    ) -> Result<Self, GpuError> {
        if width == 0 || height == 0 {
            return Err(GpuError::Unsupported(
                "offscreen dimensions must be non-zero".into(),
            ));
        }
        if !matches!(
            format,
            wgpu::TextureFormat::Rgba8UnormSrgb
                | wgpu::TextureFormat::Bgra8UnormSrgb
                | wgpu::TextureFormat::Rgba8Unorm
                | wgpu::TextureFormat::Bgra8Unorm
        ) {
            return Err(GpuError::Unsupported(
                "offscreen format must be an 8-bit RGBA/BGRA format".into(),
            ));
        }
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ayas offscreen rgba8-srgb"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::COPY_SRC
                | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Ok(Self {
            width,
            height,
            view,
            format,
            texture,
        })
    }

    /// Copies the texture to a tightly packed row-major RGBA byte vector.
    pub fn read_rgba(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Result<Vec<u8>, GpuError> {
        let row_bytes = self
            .width
            .checked_mul(4)
            .ok_or_else(|| GpuError::Readback("row size overflow".into()))?;
        let padded = align_copy_row(row_bytes);
        let (encoder, buffer) =
            readback_encoder(device, &self.texture, self.width, self.height, padded)?;
        queue.submit(Some(encoder.finish()));
        let bytes = map_readback(device, &buffer)?;
        let mut result = strip_padding(&bytes, self.width, self.height, padded)?;
        if matches!(
            self.format,
            wgpu::TextureFormat::Bgra8UnormSrgb | wgpu::TextureFormat::Bgra8Unorm
        ) {
            for i in (0..result.len()).step_by(4) {
                result.swap(i, i + 2);
            }
        }
        buffer.unmap();
        Ok(result)
    }
}

fn readback_encoder(
    device: &wgpu::Device,
    texture: &wgpu::Texture,
    width: u32,
    height: u32,
    padded: u32,
) -> Result<(wgpu::CommandEncoder, wgpu::Buffer), GpuError> {
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("ayas readback"),
        size: u64::from(padded) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("ayas readback encoder"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    Ok((encoder, buffer))
}

fn map_readback(device: &wgpu::Device, buffer: &wgpu::Buffer) -> Result<Vec<u8>, GpuError> {
    let slice = buffer.slice(..);
    let (sender, receiver) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
        let _ = sender.send(result);
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|error| GpuError::Readback(error.to_string()))?;
    receiver
        .recv()
        .map_err(|error| GpuError::Readback(error.to_string()))?
        .map_err(|error| GpuError::Readback(error.to_string()))?;
    let mapped = slice
        .get_mapped_range()
        .map_err(|error| GpuError::Readback(error.to_string()))?;
    Ok(mapped.to_vec())
}
/// Aligns a row byte count to the wgpu copy-buffer boundary.
pub fn align_copy_row(bytes: u32) -> u32 {
    bytes.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT
}

/// Removes row padding from a mapped readback buffer.
pub fn strip_padding(
    bytes: &[u8],
    width: u32,
    height: u32,
    padded: u32,
) -> Result<Vec<u8>, GpuError> {
    let row = usize::try_from(width)
        .ok()
        .and_then(|v| v.checked_mul(4))
        .ok_or_else(|| GpuError::Readback("row size overflow".into()))?;
    let stride = usize::try_from(padded).map_err(|error| GpuError::Readback(error.to_string()))?;
    let required = stride
        .checked_mul(height as usize)
        .ok_or_else(|| GpuError::Readback("buffer size overflow".into()))?;
    if stride < row || bytes.len() < required {
        return Err(GpuError::Readback(
            "mapped buffer is shorter than its padded rows".into(),
        ));
    }
    let mut output = Vec::with_capacity(row * height as usize);
    for y in 0..height as usize {
        output.extend_from_slice(&bytes[y * stride..y * stride + row]);
    }
    Ok(output)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "test assertions use unwrap for concise diagnostics"
)]
mod tests {
    use super::*;

    #[test]
    fn strips_padding_for_each_row() {
        let mut source = vec![0; 512];
        source[..8].copy_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
        source[256..264].copy_from_slice(&[9, 10, 11, 12, 13, 14, 15, 16]);
        assert_eq!(
            strip_padding(&source, 2, 2, 256).unwrap(),
            [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]
        );
        assert_eq!(align_copy_row(8), 256);
    }
}
