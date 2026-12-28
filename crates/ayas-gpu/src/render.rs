use crate::{
    context::{GpuContext, GpuError},
    pipeline::{Instance, linear_color},
    plan::plan_batches,
    target::OffscreenTarget,
};
use ayas_scene::{Color, DisplayList, Rect};
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Viewport {
    size: [f32; 2],
}

/// Counts rendered and skipped operations for one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RenderStats {
    /// Number of rectangle instances submitted.
    pub rects: usize,
    /// Number of non-empty clip batches submitted.
    pub batches: usize,
    /// Number of unsupported operations skipped.
    pub skipped: usize,
}

/// Instanced rounded-rectangle renderer for sRGB targets.
pub struct Renderer {
    pipeline: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
}

impl Renderer {
    /// Builds the WGSL pipeline. Colors and clear values are converted to linear light;
    /// the sRGB attachment encodes them on write, as confirmed by GPU readback tests.
    #[allow(
        clippy::too_many_lines,
        reason = "wgpu pipeline descriptor is one cohesive configuration"
    )]
    pub fn new(ctx: &GpuContext) -> Self {
        let layout = ctx
            .device
            .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: Some("ayas viewport layout"),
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
            });
        let shader = ctx
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("ayas rounded rectangle shader"),
                source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
            });
        let pipeline_layout = ctx
            .device
            .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("ayas pipeline layout"),
                bind_group_layouts: &[Some(&layout)],
                immediate_size: 0,
            });
        let attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4];
        let pipeline = ctx
            .device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("ayas rounded rectangle pipeline"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<Instance>() as u64,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &attributes,
                    })],
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fs_main"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: wgpu::TextureFormat::Rgba8UnormSrgb,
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
            });
        Self { pipeline, layout }
    }

    /// Renders a display list into a caller-provided sRGB texture view.
    #[allow(
        clippy::too_many_arguments,
        reason = "matches the documented renderer API"
    )]
    pub fn render(
        &self,
        ctx: &GpuContext,
        target_view: &wgpu::TextureView,
        width: u32,
        height: u32,
        clear: Color,
        list: &DisplayList,
    ) -> Result<RenderStats, GpuError> {
        if width == 0 || height == 0 {
            return Err(GpuError::Unsupported(
                "render dimensions must be non-zero".into(),
            ));
        }
        let viewport = Rect {
            x: 0.0,
            y: 0.0,
            width: width as f32,
            height: height as f32,
        };
        let (batches, skipped) = plan_batches(list, viewport);
        let bind_group = viewport_bind_group(ctx, &self.layout, width, height);
        submit_batches(
            ctx,
            &self.pipeline,
            target_view,
            width,
            height,
            clear,
            &bind_group,
            &batches,
        );
        let rects = batches.iter().map(|batch| batch.instances.len()).sum();
        let submitted_batches = batches
            .iter()
            .filter(|batch| !batch.instances.is_empty())
            .count();
        Ok(RenderStats {
            rects,
            batches: submitted_batches,
            skipped: skipped.len(),
        })
    }

    /// Renders manual instances, including border data not carried by scene Rect ops.
    #[allow(
        clippy::too_many_arguments,
        reason = "matches the documented render-to-readback API"
    )]
    pub fn render_instances_to_rgba(
        &self,
        ctx: &GpuContext,
        width: u32,
        height: u32,
        clear: Color,
        instances: &[Instance],
    ) -> Result<(Vec<u8>, RenderStats), GpuError> {
        let target = OffscreenTarget::new(&ctx.device, width, height)?;
        let bind_group = viewport_bind_group(ctx, &self.layout, width, height);
        let batch = crate::plan::DrawBatch {
            scissor: None,
            instances: instances.to_vec(),
        };
        submit_batches(
            ctx,
            &self.pipeline,
            &target.view,
            width,
            height,
            clear,
            &bind_group,
            &[batch],
        );
        let pixels = target.read_rgba(&ctx.device, &ctx.queue)?;
        Ok((
            pixels,
            RenderStats {
                rects: instances.len(),
                batches: usize::from(!instances.is_empty()),
                skipped: 0,
            },
        ))
    }

    /// Renders and reads back a tightly packed RGBA8 sRGB image.
    #[allow(
        clippy::too_many_arguments,
        reason = "matches the documented render-to-readback API"
    )]
    pub fn render_to_rgba(
        &self,
        ctx: &GpuContext,
        width: u32,
        height: u32,
        clear: Color,
        list: &DisplayList,
    ) -> Result<(Vec<u8>, RenderStats), GpuError> {
        let target = OffscreenTarget::new(&ctx.device, width, height)?;
        let stats = self.render(ctx, &target.view, width, height, clear, list)?;
        let pixels = target.read_rgba(&ctx.device, &ctx.queue)?;
        Ok((pixels, stats))
    }
}

fn viewport_bind_group(
    ctx: &GpuContext,
    layout: &wgpu::BindGroupLayout,
    width: u32,
    height: u32,
) -> wgpu::BindGroup {
    let buffer = ctx
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ayas viewport"),
            contents: bytemuck::bytes_of(&Viewport {
                size: [width as f32, height as f32],
            }),
            usage: wgpu::BufferUsages::UNIFORM,
        });
    ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ayas viewport bind group"),
        layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    })
}

#[allow(
    clippy::too_many_arguments,
    reason = "keeps the render-pass configuration explicit"
)]
fn submit_batches(
    ctx: &GpuContext,
    pipeline: &wgpu::RenderPipeline,
    target: &wgpu::TextureView,
    width: u32,
    height: u32,
    clear: Color,
    bind_group: &wgpu::BindGroup,
    batches: &[crate::plan::DrawBatch],
) {
    let mut encoder = ctx
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("ayas render encoder"),
        });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ayas render pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear_load(clear)),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_bind_group(0, bind_group, &[]);
        draw_batches(ctx, &mut pass, width, height, batches);
    }
    ctx.queue.submit(Some(encoder.finish()));
}

fn draw_batches(
    ctx: &GpuContext,
    pass: &mut wgpu::RenderPass<'_>,
    width: u32,
    height: u32,
    batches: &[crate::plan::DrawBatch],
) {
    for batch in batches.iter().filter(|batch| !batch.instances.is_empty()) {
        let buffer = ctx
            .device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("ayas rectangle instances"),
                contents: bytemuck::cast_slice(&batch.instances),
                usage: wgpu::BufferUsages::VERTEX,
            });
        if let Some(clip) = batch.scissor {
            pass.set_scissor_rect(
                clip.x.floor().max(0.0) as u32,
                clip.y.floor().max(0.0) as u32,
                clip.width.ceil().max(1.0) as u32,
                clip.height.ceil().max(1.0) as u32,
            );
        } else {
            pass.set_scissor_rect(0, 0, width, height);
        }
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.draw(0..6, 0..batch.instances.len() as u32);
    }
}

fn clear_load(color: Color) -> wgpu::Color {
    let linear = linear_color(color);
    wgpu::Color {
        r: f64::from(linear[0]),
        g: f64::from(linear[1]),
        b: f64::from(linear[2]),
        a: f64::from(linear[3]),
    }
}

use wgpu::util::DeviceExt;
