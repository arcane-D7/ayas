//! Cached offscreen layer targets and deterministic child translation.
use crate::context::GpuContext;
use ayas_scene::{DisplayList, Op, Point, Rect};
use std::collections::HashMap;

pub(super) struct LayerEntry {
    _texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub bounds: Rect,
    pub width: u32,
    pub height: u32,
    pub hash: u64,
}

#[derive(Default)]
pub(super) struct LayerCache {
    entries: HashMap<u64, LayerEntry>,
}
impl LayerCache {
    pub fn get(&self, id: u64) -> Option<&LayerEntry> {
        self.entries.get(&id)
    }
    pub fn insert(&mut self, id: u64, entry: LayerEntry) {
        self.entries.insert(id, entry);
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

pub(super) struct LayerEntrySpec {
    pub width: u32,
    pub height: u32,
    pub bounds: Rect,
    pub hash: u64,
    pub format: wgpu::TextureFormat,
}

pub(super) fn make_entry(ctx: &GpuContext, spec: LayerEntrySpec) -> LayerEntry {
    let LayerEntrySpec {
        width,
        height,
        bounds,
        hash,
        format,
    } = spec;
    let texture = ctx.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("ayas cached layer"),
        size: wgpu::Extent3d {
            width: width.max(1),
            height: height.max(1),
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        texture_binding_view_dimension: Some(wgpu::TextureViewDimension::D2),
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    let view = texture.create_view(&Default::default());
    LayerEntry {
        _texture: texture,
        view,
        bounds,
        width: width.max(1),
        height: height.max(1),
        hash,
    }
}

pub(super) fn hash(children: &[Op], bounds: Rect, width: u32, height: u32) -> u64 {
    let base = DisplayList {
        ops: children.to_vec(),
    }
    .stable_hash();
    [
        base,
        u64::from(bounds.x.to_bits()),
        u64::from(bounds.y.to_bits()),
        u64::from(bounds.width.to_bits()),
        u64::from(bounds.height.to_bits()),
        u64::from(width),
        u64::from(height),
    ]
    .into_iter()
    .flat_map(u64::to_le_bytes)
    .fold(0xcbf29ce484222325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

pub(super) fn translated(children: &[Op], dx: f32, dy: f32) -> Vec<Op> {
    children
        .iter()
        .cloned()
        .map(|mut op| {
            translate_op(&mut op, dx, dy);
            op
        })
        .collect()
}

fn translate_op(op: &mut Op, dx: f32, dy: f32) {
    match op {
        Op::Rect { rect, .. } | Op::Image { rect, .. } | Op::Shadow { rect, .. } => {
            translate_rect(rect, dx, dy)
        }
        Op::Text { origin, .. } => translate_point(origin, dx, dy),
        Op::TextRun { origin, .. } => translate_point(origin, dx, dy),
        Op::Clip { rect, children } => {
            translate_rect(rect, dx, dy);
            for child in children {
                translate_op(child, dx, dy);
            }
        }
        Op::Layer { children, .. } => {
            for child in children {
                translate_op(child, dx, dy);
            }
        }
    }
}

fn translate_rect(rect: &mut Rect, dx: f32, dy: f32) {
    rect.x += dx;
    rect.y += dy;
}
fn translate_point(point: &mut Point, dx: f32, dy: f32) {
    point.x += dx;
    point.y += dy;
}
