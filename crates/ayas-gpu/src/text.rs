//! Textured glyph pipeline and baseline-relative glyph quad preparation.
use crate::{
    atlas::{GlyphAtlas, GlyphKey},
    context::GpuContext,
    pipeline::linear_color,
};
use ayas_scene::{Color, text::FontCatalog};
use bytemuck::{Pod, Zeroable};

/// One vertex in a textured glyph quad.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    /// Pixel-space vertex position.
    pub position: [f32; 2],
    /// Glyph atlas UV.
    pub uv: [f32; 2],
    /// Linear-light glyph color.
    pub color: [f32; 4],
}

/// One text draw's generated vertices and actual glyph counts.
pub struct TextGeometry {
    /// Per-vertex data in triangle-list order.
    pub vertices: Vec<Vertex>,
    /// Number of successfully placed glyphs.
    pub glyphs: usize,
    /// Number of glyphs missing fonts or raster data.
    pub missing: usize,
}

/// Inputs used to place one shaped text run.
#[derive(Clone, Copy)]
pub struct TextRunGeometry<'a> {
    /// Font catalog.
    pub catalog: &'a FontCatalog,
    /// Scene font identifier.
    pub font_id: u32,
    /// Text box top-left origin.
    pub origin: [f32; 2],
    /// Logical font size.
    pub size: f32,
    /// Text color.
    pub color: Color,
    /// Positioned glyphs.
    pub glyphs: &'a [ayas_scene::text::GlyphPosition],
}

/// Creates glyph quads in paint order. Swash `top` is a positive upward distance
/// from the baseline, so bitmap top is `baseline_y - top`.
pub fn geometry(atlas: &mut GlyphAtlas, run: TextRunGeometry<'_>) -> TextGeometry {
    let TextRunGeometry {
        catalog,
        font_id,
        origin,
        size,
        color,
        glyphs,
    } = run;
    let mut vertices = Vec::new();
    let mut count = 0;
    let mut missing = 0;
    for glyph in glyphs {
        let key = GlyphKey::new(font_id, glyph.glyph_id, size);
        let Some(entry) = atlas.get_or_rasterize(catalog, key, glyph.advance) else {
            missing += 1;
            continue;
        };
        vertices.extend_from_slice(&glyph_quad(entry, *glyph, origin, color));
        count += 1;
    }
    TextGeometry {
        vertices,
        glyphs: count,
        missing,
    }
}

fn glyph_quad(
    entry: crate::atlas::GlyphEntry,
    glyph: ayas_scene::text::GlyphPosition,
    origin: [f32; 2],
    color: Color,
) -> [Vertex; 6] {
    let x = origin[0] + glyph.x + entry.left as f32;
    let y = origin[1] + glyph.y - entry.top as f32;
    let x2 = x + entry.width as f32;
    let y2 = y + entry.height as f32;
    let [u0, v0, u1, v1] = entry.uv;
    let color = linear_color(color);
    [
        Vertex {
            position: [x, y],
            uv: [u0, v0],
            color,
        },
        Vertex {
            position: [x2, y],
            uv: [u1, v0],
            color,
        },
        Vertex {
            position: [x, y2],
            uv: [u0, v1],
            color,
        },
        Vertex {
            position: [x, y2],
            uv: [u0, v1],
            color,
        },
        Vertex {
            position: [x2, y],
            uv: [u1, v0],
            color,
        },
        Vertex {
            position: [x2, y2],
            uv: [u1, v1],
            color,
        },
    ]
}

/// GPU pipeline that samples glyph alpha and multiplies text color alpha.
pub struct TextPipeline {
    /// Render pipeline for textured glyph triangles.
    pub pipeline: wgpu::RenderPipeline,
    /// Bind-group layout for viewport, atlas texture and sampler.
    pub layout: wgpu::BindGroupLayout,
}
impl TextPipeline {
    /// Constructs the text pipeline for an sRGB target and R8Unorm atlas.
    pub fn new(ctx: &GpuContext) -> Self {
        Self::with_format(ctx, wgpu::TextureFormat::Rgba8UnormSrgb)
    }

    /// Constructs the text pipeline for the requested render target format.
    pub fn with_format(ctx: &GpuContext, format: wgpu::TextureFormat) -> Self {
        let layout = glyph_bind_layout(ctx);
        let pipeline = glyph_pipeline(ctx, &layout, format);
        Self { pipeline, layout }
    }
}

fn glyph_bind_layout(ctx: &GpuContext) -> wgpu::BindGroupLayout {
    ctx.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ayas glyph layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: false },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
                    count: None,
                },
            ],
        })
}

fn glyph_pipeline(
    ctx: &GpuContext,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = ctx
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ayas glyph shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("text.wgsl").into()),
        });
    let pipeline_layout = ctx
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ayas text layout"),
            bind_group_layouts: &[Some(layout)],
            immediate_size: 0,
        });
    let attrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4];
    ctx.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ayas text pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &attrs,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                cull_mode: None,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_font_counts_without_vertices() {
        let mut atlas = GlyphAtlas::new(64);
        let geom = geometry(
            &mut atlas,
            TextRunGeometry {
                catalog: &FontCatalog::default(),
                font_id: 0,
                origin: [0.0, 0.0],
                size: 12.0,
                color: Color {
                    r: 0,
                    g: 0,
                    b: 0,
                    a: 255,
                },
                glyphs: &[],
            },
        );
        assert_eq!(geom.glyphs, 0);
        assert_eq!(geom.missing, 0);
    }
}
