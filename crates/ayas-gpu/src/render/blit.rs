//! Format-specific full-frame texture blit pipeline.

use crate::{GpuContext, GpuError};

/// Inputs to a frame blit operation.
pub(super) struct BlitRequest<'a> {
    pub ctx: &'a GpuContext,
    pub target: &'a wgpu::TextureView,
    pub width: u32,
    pub height: u32,
    pub frame: &'a wgpu::TextureView,
    pub frame_format: wgpu::TextureFormat,
}

/// Cached sampler pipeline for one surface output format.
pub(super) struct BlitPipeline {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
}

impl BlitPipeline {
    /// Builds a fullscreen textured-triangle pipeline for a surface format.
    pub(super) fn new(ctx: &GpuContext, output_format: wgpu::TextureFormat) -> Self {
        let layout = make_layout(ctx);
        let pipeline = make_pipeline(ctx, &layout, output_format);
        let sampler = make_sampler(ctx);
        Self {
            pipeline,
            layout,
            sampler,
        }
    }

    /// Draws the frame at one-to-one dimensions into a cleared surface target.
    pub(super) fn render(&self, request: BlitRequest<'_>) -> Result<(), GpuError> {
        validate(&request)?;
        let group = bind_frame(self, &request);
        let mut encoder =
            request
                .ctx
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("ayas frame blit encoder"),
                });
        submit_blit(self, &request, &group, &mut encoder);
        request.ctx.queue.submit(Some(encoder.finish()));
        Ok(())
    }
}

fn validate(request: &BlitRequest<'_>) -> Result<(), GpuError> {
    if request.width == 0 || request.height == 0 {
        return Err(GpuError::Unsupported(
            "blit dimensions must be non-zero".into(),
        ));
    }
    if !matches!(
        request.frame_format,
        wgpu::TextureFormat::Rgba8UnormSrgb
            | wgpu::TextureFormat::Bgra8UnormSrgb
            | wgpu::TextureFormat::Rgba8Unorm
            | wgpu::TextureFormat::Bgra8Unorm
    ) {
        return Err(GpuError::Unsupported(
            "blit frame format must be an 8-bit RGBA/BGRA format".into(),
        ));
    }
    Ok(())
}

fn bind_frame(pipeline: &BlitPipeline, request: &BlitRequest<'_>) -> wgpu::BindGroup {
    request
        .ctx
        .device
        .create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("ayas frame blit bindings"),
            layout: &pipeline.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(request.frame),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&pipeline.sampler),
                },
            ],
        })
}

fn submit_blit(
    pipeline: &BlitPipeline,
    request: &BlitRequest<'_>,
    group: &wgpu::BindGroup,
    encoder: &mut wgpu::CommandEncoder,
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("ayas frame blit pass"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: request.target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(&pipeline.pipeline);
    pass.set_bind_group(0, group, &[]);
    pass.set_viewport(
        0.0,
        0.0,
        request.width as f32,
        request.height as f32,
        0.0,
        1.0,
    );
    pass.draw(0..3, 0..1);
}

fn make_layout(ctx: &GpuContext) -> wgpu::BindGroupLayout {
    ctx.device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("ayas frame blit layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        })
}

fn make_pipeline(
    ctx: &GpuContext,
    layout: &wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
) -> wgpu::RenderPipeline {
    let shader = ctx
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("ayas frame blit shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("blit.wgsl").into()),
        });
    let pipeline_layout = ctx
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("ayas frame blit pipeline layout"),
            bind_group_layouts: &[Some(layout)],
            immediate_size: 0,
        });
    ctx.device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ayas frame blit pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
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

fn make_sampler(ctx: &GpuContext) -> wgpu::Sampler {
    ctx.device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("ayas nearest frame blit sampler"),
        address_mode_u: wgpu::AddressMode::ClampToEdge,
        address_mode_v: wgpu::AddressMode::ClampToEdge,
        mag_filter: wgpu::FilterMode::Nearest,
        min_filter: wgpu::FilterMode::Nearest,
        mipmap_filter: wgpu::MipmapFilterMode::Nearest,
        ..Default::default()
    })
}
