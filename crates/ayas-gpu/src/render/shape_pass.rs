//! Legacy manual-instance pass for the rounded-rectangle pipeline.
use crate::{context::GpuContext, render::clear_load};
use ayas_scene::Color;
use wgpu::util::DeviceExt;

#[allow(
    clippy::too_many_arguments,
    reason = "keeps manual render target configuration explicit"
)]
pub(super) fn submit_batches(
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
