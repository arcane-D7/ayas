//! GPU shadow and image pipelines with exact nearest image sampling.
use crate::{
    context::GpuContext,
    image::{ImageSource, checksum_rgba},
    pipeline::linear_color,
};
use ayas_scene::{Color, Corners, Rect};
use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct ShadowInstance {
    quad: [f32; 4],
    shape: [f32; 4],
    radii: [f32; 4],
    color: [f32; 4],
    blur: f32,
}
pub(super) struct ShadowSpec {
    pub rect: Rect,
    pub radius: Corners,
    pub color: Color,
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
}
impl ShadowInstance {
    pub fn new(spec: ShadowSpec) -> Self {
        let ShadowSpec {
            rect,
            radius,
            color,
            offset_x,
            offset_y,
            blur,
        } = spec;
        let blur = blur.max(0.01);
        let shape = [
            rect.x + offset_x,
            rect.y + offset_y,
            rect.width,
            rect.height,
        ];
        Self {
            quad: [
                shape[0] - blur,
                shape[1] - blur,
                shape[2] + 2.0 * blur,
                shape[3] + 2.0 * blur,
            ],
            shape,
            radii: [
                radius.top_left,
                radius.top_right,
                radius.bottom_right,
                radius.bottom_left,
            ],
            color: linear_color(color),
            blur,
        }
    }
}

/// One pixel-space image vertex.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct ImageVertex {
    pub position: [f32; 2],
    pub uv: [f32; 2],
}
impl ImageVertex {
    pub fn quad(rect: Rect) -> [Self; 6] {
        let (x, y, x2, y2) = (rect.x, rect.y, rect.x + rect.width, rect.y + rect.height);
        [
            Self {
                position: [x, y],
                uv: [0., 0.],
            },
            Self {
                position: [x2, y],
                uv: [1., 0.],
            },
            Self {
                position: [x, y2],
                uv: [0., 1.],
            },
            Self {
                position: [x, y2],
                uv: [0., 1.],
            },
            Self {
                position: [x2, y],
                uv: [1., 0.],
            },
            Self {
                position: [x2, y2],
                uv: [1., 1.],
            },
        ]
    }
}

pub(super) struct ImageGpu {
    _texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    width: u32,
    height: u32,
    checksum: u64,
}
impl ImageGpu {
    pub fn matches(&self, source: &ImageSource, checksum: u64) -> bool {
        self.width == source.width && self.height == source.height && self.checksum == checksum
    }
    pub fn upload(ctx: &GpuContext, source: &ImageSource) -> Self {
        let texture = ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("ayas stored image"),
            size: wgpu::Extent3d {
                width: source.width,
                height: source.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2),
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        ctx.queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &source.rgba,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(source.width * 4),
                rows_per_image: Some(source.height),
            },
            wgpu::Extent3d {
                width: source.width,
                height: source.height,
                depth_or_array_layers: 1,
            },
        );
        let view = texture.create_view(&Default::default());
        Self {
            _texture: texture,
            view,
            width: source.width,
            height: source.height,
            checksum: checksum_rgba(&source.rgba),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct ImageUniforms {
    viewport: [f32; 2],
    premultiplied: u32,
    padding: u32,
}

pub(super) struct ImageBindOptions {
    pub width: u32,
    pub height: u32,
    pub premultiplied: bool,
}

pub(super) struct EffectPipelines {
    pub shadow: wgpu::RenderPipeline,
    pub shadow_layout: wgpu::BindGroupLayout,
    pub image: wgpu::RenderPipeline,
    pub image_layout: wgpu::BindGroupLayout,
    pub image_sampler: wgpu::Sampler,
}
impl EffectPipelines {
    pub fn with_format(ctx: &GpuContext, format: wgpu::TextureFormat) -> Self {
        let (shadow_layout, shadow) = make_shadow_pipeline(ctx, format);
        let image_layout = make_image_layout(ctx);
        let image = make_image_pipeline(ctx, &image_layout, format);
        let image_sampler = make_image_sampler(ctx);
        Self {
            shadow,
            shadow_layout,
            image,
            image_layout,
            image_sampler,
        }
    }
    pub fn image_bind_group(
        &self,
        ctx: &GpuContext,
        view: &wgpu::TextureView,
        options: ImageBindOptions,
    ) -> wgpu::BindGroup {
        let ImageBindOptions {
            width,
            height,
            premultiplied,
        } = options;
        let uniform = ctx
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("ayas image viewport"),
                contents: bytemuck::bytes_of(&ImageUniforms {
                    viewport: [width as f32, height as f32],
                    premultiplied: u32::from(premultiplied),
                    padding: 0,
                }),
                usage: wgpu::BufferUsages::UNIFORM,
            });
        ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ayas image bind group"),
            layout: &self.image_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.image_sampler),
                },
            ],
        })
    }
}

struct InstanceSpec<'a> {
    label: &'static str,
    formats: &'a [wgpu::VertexFormat],
    stride: u64,
}
fn make_shadow_pipeline(
    ctx: &GpuContext,
    format: wgpu::TextureFormat,
) -> (wgpu::BindGroupLayout, wgpu::RenderPipeline) {
    let layout = uniform_layout(ctx, "ayas shadow uniforms");
    let shader = ctx
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ayas shadow shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shadow.wgsl").into()),
        });
    let spec = InstanceSpec {
        label: "ayas shadow",
        formats: &[
            wgpu::VertexFormat::Float32x4,
            wgpu::VertexFormat::Float32x4,
            wgpu::VertexFormat::Float32x4,
            wgpu::VertexFormat::Float32x4,
            wgpu::VertexFormat::Float32,
        ],
        stride: std::mem::size_of::<ShadowInstance>() as u64,
    };
    let pipeline = instanced_pipeline(ctx, &layout, &shader, spec, format);
    (layout, pipeline)
}
fn make_image_layout(ctx: &GpuContext) -> wgpu::BindGroupLayout {
    ctx.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ayas image bind layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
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
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        })
}
fn make_image_pipeline(
    ctx: &GpuContext,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = ctx
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ayas image shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../image.wgsl").into()),
        });
    let pl = ctx
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ayas image layout"),
            bind_group_layouts: &[Some(layout)],
            immediate_size: 0,
        });
    let attrs = wgpu::vertex_attr_array![0=>Float32x2,1=>Float32x2];
    ctx.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ayas image pipeline"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<ImageVertex>() as u64,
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
fn make_image_sampler(ctx: &GpuContext) -> wgpu::Sampler {
    // Nearest filtering preserves exact source texels for enlarged pixel-art images.
    ctx.device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("ayas image nearest sampler"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Nearest,
        min_filter: wgpu::FilterMode::Nearest,
        mipmap_filter: wgpu::MipmapFilterMode::Nearest,
        ..Default::default()
    })
}
fn uniform_layout(ctx: &GpuContext, label: &'static str) -> wgpu::BindGroupLayout {
    ctx.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some(label),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        })
}
fn instanced_pipeline(
    ctx: &GpuContext,
    layout: &wgpu::BindGroupLayout,
    shader: &wgpu::ShaderModule,
    spec: InstanceSpec<'_>,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let pl = ctx
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(spec.label),
            bind_group_layouts: &[Some(layout)],
            immediate_size: 0,
        });
    let mut offset = 0;
    let attrs: Vec<_> = spec
        .formats
        .iter()
        .enumerate()
        .map(|(index, format)| {
            let attr = wgpu::VertexAttribute {
                format: *format,
                offset,
                shader_location: index as u32,
            };
            offset += format.size();
            attr
        })
        .collect();
    ctx.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(spec.label),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: spec.stride,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &attrs,
                })],
            },
            fragment: Some(wgpu::FragmentState {
                module: shader,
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
