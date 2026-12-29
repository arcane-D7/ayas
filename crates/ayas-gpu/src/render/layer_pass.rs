//! Recursive offscreen-layer invalidation and render preparation.
use crate::{
    context::{GpuContext, GpuError},
    image::TextureStore,
    render::text_pass::{FrameDraw, PreparedFrame},
    render::{FrameRequest, RenderStats, Renderer, layer},
};
use ayas_scene::{Color, DisplayList, Op, Rect, text::FontCatalog};

pub(super) struct LayerContext<'a> {
    pub ctx: &'a GpuContext,
    pub catalog: &'a FontCatalog,
    pub textures: Option<&'a TextureStore>,
    pub viewport: Rect,
    pub depth: u8,
}
struct LayerRequest {
    id: u64,
    children: Vec<Op>,
    raw_bounds: Rect,
}

pub(super) fn resolve(
    renderer: &mut Renderer,
    prepared: &mut PreparedFrame,
    context: LayerContext<'_>,
) -> Result<(), GpuError> {
    let mut resolved = Vec::new();
    for draw in std::mem::take(&mut prepared.draws) {
        match draw {
            FrameDraw::Layer {
                id,
                children,
                bounds,
                scissor,
            } => {
                let request = LayerRequest {
                    id,
                    children,
                    raw_bounds: bounds,
                };
                if let Some(bounds) = resolve_one(renderer, request, &context, &mut prepared.stats)?
                {
                    resolved.push(FrameDraw::LayerComposite {
                        id,
                        rect: bounds,
                        scissor,
                    });
                }
            }
            other => resolved.push(other),
        }
    }
    prepared.stats.batches = resolved.len();
    prepared.draws = resolved;
    Ok(())
}

struct ResolvedLayer {
    bounds: Rect,
    width: u32,
    height: u32,
    hash: u64,
}

fn resolve_one(
    renderer: &mut Renderer,
    request: LayerRequest,
    context: &LayerContext<'_>,
    stats: &mut RenderStats,
) -> Result<Option<Rect>, GpuError> {
    if request.children.is_empty()
        || request.raw_bounds.width <= 0.0
        || request.raw_bounds.height <= 0.0
    {
        return Ok(None);
    }
    if context.depth >= 8 {
        stats.skipped += 1;
        return Ok(None);
    }
    let Some(bounds) = request.raw_bounds.intersection(context.viewport) else {
        return Ok(None);
    };
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return Ok(None);
    }
    let (width, height) = (
        bounds.width.ceil().max(1.0) as u32,
        bounds.height.ceil().max(1.0) as u32,
    );
    let content_hash = layer::hash(&request.children, bounds, width, height);
    if renderer.layers.get(request.id).is_some_and(|entry| {
        entry.hash == content_hash
            && entry.width == width
            && entry.height == height
            && entry.bounds == bounds
    }) {
        stats.layers_cached += 1;
        return Ok(Some(bounds));
    }
    render_layer_entry(
        renderer,
        &request,
        context,
        stats,
        ResolvedLayer {
            bounds,
            width,
            height,
            hash: content_hash,
        },
    )
}

fn render_layer_entry(
    renderer: &mut Renderer,
    request: &LayerRequest,
    context: &LayerContext<'_>,
    stats: &mut RenderStats,
    target: ResolvedLayer,
) -> Result<Option<Rect>, GpuError> {
    let ResolvedLayer {
        bounds,
        width,
        height,
        hash,
    } = target;
    let entry = layer::make_entry(
        context.ctx,
        layer::LayerEntrySpec {
            width,
            height,
            bounds,
            hash,
            format: renderer.format,
        },
    );
    let local = DisplayList {
        ops: layer::translated(&request.children, -bounds.x, -bounds.y),
    };
    let child = renderer.render_frame_depth(
        context.ctx,
        FrameRequest {
            target: &entry.view,
            width,
            height,
            clear: Color {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            },
            list: &local,
            catalog: context.catalog,
            textures: context.textures,
            depth: context.depth + 1,
        },
    )?;
    renderer.layers.insert(request.id, entry);
    stats.layers_rendered += 1 + child.layers_rendered;
    stats.layers_cached += child.layers_cached;
    Ok(Some(bounds))
}
