//! Ordered text and rectangle command preparation and submission.
use crate::image::TextureStore;
use crate::{
    atlas::GlyphAtlas,
    context::GpuContext,
    pipeline::Instance,
    render::{RenderStats, Viewport, layer::LayerCache},
    text::{TextGeometry, TextPipeline, TextRunGeometry},
};
use ayas_scene::{Color, DisplayList, Op, Rect, text::FontCatalog};
use bytemuck::cast_slice;
use wgpu::util::DeviceExt;

use super::effects::{EffectPipelines, ImageBindOptions, ImageVertex, ShadowInstance, ShadowSpec};
use crate::render::effects::ImageGpu;
use std::collections::HashMap;

pub(super) enum FrameDraw {
    Rect {
        instances: Vec<Instance>,
        scissor: Option<Rect>,
    },
    Text {
        geometry: TextGeometry,
        scissor: Option<Rect>,
    },
    Shadow {
        instance: ShadowInstance,
        scissor: Option<Rect>,
    },
    Image {
        source: String,
        rect: Rect,
        scissor: Option<Rect>,
    },
    Layer {
        id: u64,
        children: Vec<Op>,
        bounds: Rect,
        scissor: Option<Rect>,
    },
    LayerComposite {
        id: u64,
        rect: Rect,
        scissor: Option<Rect>,
    },
}

pub(super) struct PreparedFrame {
    pub draws: Vec<FrameDraw>,
    pub stats: RenderStats,
}

struct Builder<'a> {
    atlas: &'a mut GlyphAtlas,
    catalog: &'a FontCatalog,
    viewport: Rect,
    textures: Option<&'a TextureStore>,
    draws: Vec<FrameDraw>,
    stats: RenderStats,
}

impl<'a> Builder<'a> {
    fn new(
        atlas: &'a mut GlyphAtlas,
        catalog: &'a FontCatalog,
        viewport: Rect,
        textures: Option<&'a TextureStore>,
    ) -> Self {
        Self {
            atlas,
            catalog,
            viewport,
            textures,
            draws: Vec::new(),
            stats: RenderStats::default(),
        }
    }

    fn walk(&mut self, ops: &[Op], active: Rect) {
        for op in ops {
            self.visit(op, active);
        }
    }

    fn visit(&mut self, op: &Op, active: Rect) {
        match op {
            Op::Rect { .. } => self.rect(op, active),
            Op::TextRun {
                origin,
                size,
                color,
                font,
                glyphs,
                ..
            } => self.text(
                TextRunGeometry {
                    catalog: self.catalog,
                    font_id: font.0,
                    origin: [origin.x, origin.y],
                    size: *size,
                    color: *color,
                    glyphs,
                },
                active,
            ),
            Op::Shadow {
                rect,
                radius,
                color,
                offset_x,
                offset_y,
                blur,
            } => {
                let spec = ShadowSpec {
                    rect: *rect,
                    radius: *radius,
                    color: *color,
                    offset_x: *offset_x,
                    offset_y: *offset_y,
                    blur: *blur,
                };
                self.draws.push(FrameDraw::Shadow {
                    instance: ShadowInstance::new(spec),
                    scissor: (active != self.viewport).then_some(active),
                });
                self.stats.shadows += 1;
            }
            Op::Image { rect, source, .. } => self.image(source, *rect, active),
            Op::Clip { rect, children } => {
                if let Some(clip) = active
                    .intersection(*rect)
                    .and_then(|r| r.intersection(self.viewport))
                {
                    self.walk(children, clip);
                }
            }
            Op::Layer { id, children } => self.draws.push(FrameDraw::Layer {
                id: *id,
                children: children.clone(),
                bounds: op.bounds(),
                scissor: (active != self.viewport).then_some(active),
            }),
            _ => self.stats.skipped += 1,
        }
    }

    fn image(&mut self, source: &str, rect: Rect, active: Rect) {
        if self.textures.and_then(|store| store.get(source)).is_some() {
            self.draws.push(FrameDraw::Image {
                source: source.to_owned(),
                rect,
                scissor: (active != self.viewport).then_some(active),
            });
            self.stats.images += 1;
        } else {
            self.stats.missing_images += 1;
        }
    }

    fn rect(&mut self, op: &Op, active: Rect) {
        if op.bounds().intersection(active).is_none() {
            return;
        }
        let Some(instance) = crate::pipeline::from_op(op) else {
            return;
        };
        let scissor = (active != self.viewport).then_some(active);
        if let Some(FrameDraw::Rect {
            instances,
            scissor: previous,
        }) = self.draws.last_mut()
            && *previous == scissor
        {
            instances.push(instance);
        } else {
            self.draws.push(FrameDraw::Rect {
                instances: vec![instance],
                scissor,
            });
        }
        self.stats.rects += 1;
    }

    fn text(&mut self, run: TextRunGeometry<'_>, active: Rect) {
        self.stats.text_runs += 1;
        let geometry = crate::text::geometry(self.atlas, run);
        self.stats.text_glyphs += geometry.glyphs;
        self.stats.missing_glyphs += geometry.missing;
        if !geometry.vertices.is_empty() {
            self.draws.push(FrameDraw::Text {
                geometry,
                scissor: (active != self.viewport).then_some(active),
            });
        }
    }
}

pub(super) fn prepare(
    atlas: &mut GlyphAtlas,
    catalog: &FontCatalog,
    list: &DisplayList,
    viewport: Rect,
    textures: Option<&TextureStore>,
) -> PreparedFrame {
    let mut builder = Builder::new(atlas, catalog, viewport, textures);
    builder.walk(&list.ops, viewport);
    builder.stats.batches = builder.draws.len();
    PreparedFrame {
        draws: builder.draws,
        stats: builder.stats,
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "binds the text pass resource set"
)]
pub(super) fn text_bind_group(
    ctx: &GpuContext,
    layout: &wgpu::BindGroupLayout,
    atlas: &wgpu::TextureView,
    sampler: &wgpu::Sampler,
    width: u32,
    height: u32,
) -> wgpu::BindGroup {
    let viewport = ctx
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ayas text viewport"),
            contents: bytemuck::bytes_of(&Viewport {
                size: [width as f32, height as f32],
            }),
            usage: wgpu::BufferUsages::UNIFORM,
        });
    ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ayas text bind group"),
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: viewport.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::TextureView(atlas),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: wgpu::BindingResource::Sampler(sampler),
            },
        ],
    })
}

pub(super) struct DrawResources<'a> {
    pub(super) ctx: &'a GpuContext,
    pub(super) shape: &'a wgpu::RenderPipeline,
    pub(super) clear_shape: &'a wgpu::RenderPipeline,
    pub(super) text: &'a TextPipeline,
    pub(super) effects: &'a EffectPipelines,
    pub(super) target: &'a wgpu::TextureView,
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) shape_group: &'a wgpu::BindGroup,
    pub(super) text_group: &'a wgpu::BindGroup,
    pub(super) shadow_group: &'a wgpu::BindGroup,
    pub(super) images: &'a HashMap<String, ImageGpu>,
    pub(super) layers: &'a LayerCache,
}

pub(super) fn submit_damage(
    resources: DrawResources<'_>,
    clear: Color,
    draws: &[FrameDraw],
    damage: &[Rect],
) {
    let mut encoder =
        resources
            .ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("ayas damaged frame"),
            });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ayas damaged pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: resources.target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let viewport = Rect {
            x: 0.0,
            y: 0.0,
            width: resources.width as f32,
            height: resources.height as f32,
        };
        let clear_instance = Instance::from_rect(viewport, clear, [0.0; 4]);
        for rect in damage {
            set_scissor(&mut pass, Some(*rect), resources.width, resources.height);
            pass.set_pipeline(resources.clear_shape);
            pass.set_bind_group(0, resources.shape_group, &[]);
            let buffer =
                resources
                    .ctx
                    .device
                    .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                        label: Some("ayas damage clear"),
                        contents: cast_slice(std::slice::from_ref(&clear_instance)),
                        usage: wgpu::BufferUsages::VERTEX,
                    });
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..6, 0..1);
            for draw in draws {
                draw_one(&mut pass, &resources, draw, Some(*rect));
            }
        }
    }
    resources.ctx.queue.submit(Some(encoder.finish()));
}

pub(super) fn submit(resources: DrawResources<'_>, clear: Color, draws: &[FrameDraw]) {
    let mut encoder =
        resources
            .ctx
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("ayas ordered frame"),
            });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("ayas ordered pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: resources.target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(super::clear_load(clear)),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        for draw in draws {
            draw_one(&mut pass, &resources, draw, None);
        }
    }
    resources.ctx.queue.submit(Some(encoder.finish()));
}

fn draw_one(
    pass: &mut wgpu::RenderPass<'_>,
    r: &DrawResources<'_>,
    draw: &FrameDraw,
    damage: Option<Rect>,
) {
    if let Some(damage) = damage
        && draw_scissor(draw).is_some_and(|clip| clip.intersection(damage).is_none())
    {
        return;
    }
    let scoped = |scissor: Option<Rect>| {
        damage.map_or(scissor, |rect| {
            scissor
                .and_then(|clip| clip.intersection(rect))
                .or(Some(rect))
        })
    };
    match draw {
        FrameDraw::Rect { instances, scissor } => draw_rect(pass, r, instances, scoped(*scissor)),
        FrameDraw::Text { geometry, scissor } => draw_text(pass, r, geometry, scoped(*scissor)),
        FrameDraw::Shadow { instance, scissor } => draw_shadow(pass, r, instance, scoped(*scissor)),
        FrameDraw::Image {
            source,
            rect,
            scissor,
        } => draw_image(pass, r, source, *rect, scoped(*scissor)),
        FrameDraw::LayerComposite { id, rect, scissor } => {
            draw_layer(pass, r, *id, *rect, scoped(*scissor))
        }
        FrameDraw::Layer { .. } => {}
    }
}

fn draw_scissor(draw: &FrameDraw) -> Option<Rect> {
    match draw {
        FrameDraw::Rect { scissor, .. }
        | FrameDraw::Text { scissor, .. }
        | FrameDraw::Shadow { scissor, .. }
        | FrameDraw::Image { scissor, .. }
        | FrameDraw::LayerComposite { scissor, .. } => *scissor,
        FrameDraw::Layer { .. } => None,
    }
}

fn draw_rect(
    pass: &mut wgpu::RenderPass<'_>,
    r: &DrawResources<'_>,
    instances: &[Instance],
    scissor: Option<Rect>,
) {
    pass.set_pipeline(r.shape);
    pass.set_bind_group(0, r.shape_group, &[]);
    set_scissor(pass, scissor, r.width, r.height);
    let buffer = r
        .ctx
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ayas ordered rects"),
            contents: cast_slice(instances),
            usage: wgpu::BufferUsages::VERTEX,
        });
    pass.set_vertex_buffer(0, buffer.slice(..));
    pass.draw(0..6, 0..instances.len() as u32);
}

fn draw_text(
    pass: &mut wgpu::RenderPass<'_>,
    r: &DrawResources<'_>,
    geometry: &TextGeometry,
    scissor: Option<Rect>,
) {
    pass.set_pipeline(&r.text.pipeline);
    pass.set_bind_group(0, r.text_group, &[]);
    set_scissor(pass, scissor, r.width, r.height);
    let buffer = r
        .ctx
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ayas glyph vertices"),
            contents: cast_slice(&geometry.vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
    pass.set_vertex_buffer(0, buffer.slice(..));
    pass.draw(0..geometry.vertices.len() as u32, 0..1);
}

fn draw_shadow(
    pass: &mut wgpu::RenderPass<'_>,
    r: &DrawResources<'_>,
    instance: &ShadowInstance,
    scissor: Option<Rect>,
) {
    pass.set_pipeline(&r.effects.shadow);
    pass.set_bind_group(0, r.shadow_group, &[]);
    set_scissor(pass, scissor, r.width, r.height);
    let buffer = r
        .ctx
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ayas shadow instance"),
            contents: cast_slice(std::slice::from_ref(instance)),
            usage: wgpu::BufferUsages::VERTEX,
        });
    pass.set_vertex_buffer(0, buffer.slice(..));
    pass.draw(0..6, 0..1);
}

fn draw_image(
    pass: &mut wgpu::RenderPass<'_>,
    r: &DrawResources<'_>,
    source: &str,
    rect: Rect,
    scissor: Option<Rect>,
) {
    let Some(image) = r.images.get(source) else {
        return;
    };
    draw_texture(
        pass,
        r,
        &image.view,
        TextureDraw {
            rect,
            scissor,
            premultiplied: false,
        },
    );
}

fn draw_layer(
    pass: &mut wgpu::RenderPass<'_>,
    r: &DrawResources<'_>,
    id: u64,
    rect: Rect,
    scissor: Option<Rect>,
) {
    if let Some(layer) = r.layers.get(id) {
        draw_texture(
            pass,
            r,
            &layer.view,
            TextureDraw {
                rect,
                scissor,
                premultiplied: true,
            },
        );
    }
}

struct TextureDraw {
    rect: Rect,
    scissor: Option<Rect>,
    premultiplied: bool,
}

fn draw_texture(
    pass: &mut wgpu::RenderPass<'_>,
    r: &DrawResources<'_>,
    view: &wgpu::TextureView,
    draw: TextureDraw,
) {
    let TextureDraw {
        rect,
        scissor,
        premultiplied,
    } = draw;
    let group = r.effects.image_bind_group(
        r.ctx,
        view,
        ImageBindOptions {
            width: r.width,
            height: r.height,
            premultiplied,
        },
    );
    pass.set_pipeline(&r.effects.image);
    pass.set_bind_group(0, &group, &[]);
    set_scissor(pass, scissor, r.width, r.height);
    let vertices = ImageVertex::quad(rect);
    let buffer = r
        .ctx
        .device
        .create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("ayas composited texture quad"),
            contents: cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
    pass.set_vertex_buffer(0, buffer.slice(..));
    pass.draw(0..6, 0..1);
}

fn set_scissor(pass: &mut wgpu::RenderPass<'_>, clip: Option<Rect>, width: u32, height: u32) {
    if let Some(clip) = clip {
        pass.set_scissor_rect(
            clip.x.floor().max(0.0) as u32,
            clip.y.floor().max(0.0) as u32,
            clip.width.ceil().max(1.0) as u32,
            clip.height.ceil().max(1.0) as u32,
        );
    } else {
        pass.set_scissor_rect(0, 0, width, height);
    }
}
