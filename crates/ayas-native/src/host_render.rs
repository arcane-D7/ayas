//! Persistent frame rendering and surface presentation.

use ayas_gpu::{FrameTarget, GpuError, RenderStats, Renderer, SurfaceContext};
use ayas_scene::{Damage, Layout, diff_in};

use crate::host_damage::{DamagePath, damage_path, scale_damage_rects};

/// Physical pixel dimensions used by native surface rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelSize {
    /// Width in physical pixels.
    pub width: u32,
    /// Height in physical pixels.
    pub height: u32,
}

/// Inputs needed to render and present a persistent surface frame.
#[derive(Clone, Copy)]
pub struct SurfaceRender<'a> {
    /// Physical surface size.
    pub size: PixelSize,
    /// Logical-to-physical scale factor.
    pub scale: f32,
    /// Current display list.
    pub list: &'a ayas_scene::DisplayList,
    /// Previously presented display list, if available.
    pub previous: Option<&'a ayas_scene::DisplayList>,
    /// Layout containing fonts for text rendering.
    pub layout: &'a Layout,
}

/// Renders damage-aware content and presents it to the surface.
pub fn render_surface(
    surface: &mut SurfaceContext,
    renderer: &mut Renderer,
    frame: &mut Option<FrameTarget>,
    frame_size: &mut (u32, u32),
    request: SurfaceRender<'_>,
) -> Result<RenderStats, GpuError> {
    let (width, height, recreated) = ensure_target(surface, frame, frame_size, request.size)?;
    let target = frame
        .as_ref()
        .ok_or_else(|| GpuError::Unsupported("frame target unavailable".into()))?;
    let damage = request.previous.map(|old| {
        diff_in(
            old,
            request.list,
            logical_viewport(width, height, request.scale),
        )
    });
    let path = damage_path(
        !recreated,
        request.previous.is_some(),
        damage.as_ref().is_some_and(|value| value.full),
        damage.as_ref().is_none_or(Damage::is_empty),
    );
    let scaled_list = (request.scale.is_finite() && request.scale > 0.0 && request.scale != 1.0)
        .then(|| request.list.scaled(request.scale));
    let list = scaled_list.as_ref().unwrap_or(request.list);
    let render_request = SurfaceRender { list, ..request };
    let context = RenderContext {
        surface,
        target,
        request: render_request,
        width,
        height,
        clear: ayas_scene::Color {
            r: 0,
            g: 0,
            b: 0,
            a: 255,
        },
    };
    let stats = render_path(renderer, context, damage, path)?;
    present_frame(surface, renderer, target, width, height)?;
    Ok(stats)
}

fn ensure_target(
    surface: &SurfaceContext,
    frame: &mut Option<FrameTarget>,
    frame_size: &mut (u32, u32),
    size: PixelSize,
) -> Result<(u32, u32, bool), GpuError> {
    let dimensions = (size.width.max(1), size.height.max(1));
    let recreated = frame.is_none() || *frame_size != dimensions;
    if recreated {
        *frame = Some(FrameTarget::new(
            &surface.gpu.device,
            dimensions.0,
            dimensions.1,
            surface.format(),
        )?);
        *frame_size = dimensions;
    }
    Ok((dimensions.0, dimensions.1, recreated))
}

fn logical_viewport(width: u32, height: u32, scale: f32) -> ayas_scene::Rect {
    ayas_scene::Rect {
        x: 0.0,
        y: 0.0,
        width: width as f32 / scale,
        height: height as f32 / scale,
    }
}

#[derive(Clone, Copy)]
struct RenderContext<'a> {
    surface: &'a SurfaceContext,
    target: &'a FrameTarget,
    request: SurfaceRender<'a>,
    width: u32,
    height: u32,
    clear: ayas_scene::Color,
}

fn render_path(
    renderer: &mut Renderer,
    context: RenderContext<'_>,
    damage: Option<Damage>,
    path: DamagePath,
) -> Result<RenderStats, GpuError> {
    match path {
        DamagePath::Full => renderer.render_frame(
            &context.surface.gpu,
            context.target.view(),
            context.width,
            context.height,
            context.clear,
            context.request.list,
            &context.request.layout.fonts,
            None,
        ),
        DamagePath::Skip => Ok(RenderStats::default()),
        DamagePath::Partial => render_damage(renderer, context, damage),
    }
}

fn render_damage(
    renderer: &mut Renderer,
    context: RenderContext<'_>,
    damage: Option<Damage>,
) -> Result<RenderStats, GpuError> {
    let rects = scale_damage_rects(
        &damage.map_or_else(Vec::new, |value| value.rects),
        context.request.scale,
        context.width,
        context.height,
    );
    renderer.render_damage(
        &context.surface.gpu,
        context.target.view(),
        context.width,
        context.height,
        context.clear,
        context.request.list,
        &context.request.layout.fonts,
        None,
        &rects,
    )
}

fn present_frame(
    surface: &mut SurfaceContext,
    renderer: &mut Renderer,
    target: &FrameTarget,
    width: u32,
    height: u32,
) -> Result<(), GpuError> {
    let acquired = surface.acquire()?;
    renderer.blit_frame(
        &surface.gpu,
        &acquired.view,
        width,
        height,
        target.view(),
        target.format(),
    )?;
    acquired.present();
    Ok(())
}

#[cfg(test)]
mod tests {
    use ayas_scene::{Color, Corners, Op, Point, Rect};

    #[test]
    fn physical_scale_doubles_list_geometry_and_text_metrics() {
        let list = ayas_scene::DisplayList {
            ops: vec![
                Op::Rect {
                    node: None,
                    rect: Rect {
                        x: 1.0,
                        y: 2.0,
                        width: 3.0,
                        height: 4.0,
                    },
                    color: Color {
                        r: 0,
                        g: 0,
                        b: 0,
                        a: 255,
                    },
                    radius: Corners {
                        top_left: 2.0,
                        top_right: 2.0,
                        bottom_right: 2.0,
                        bottom_left: 2.0,
                    },
                },
                Op::Text {
                    node: None,
                    origin: Point { x: 5.0, y: 6.0 },
                    text: "A".into(),
                    size: 10.0,
                    weight: 400,
                    color: Color {
                        r: 0,
                        g: 0,
                        b: 0,
                        a: 255,
                    },
                },
            ],
        };
        let physical = list.scaled(2.0);
        assert_eq!(
            physical.ops[0].bounds(),
            Rect {
                x: 2.0,
                y: 4.0,
                width: 6.0,
                height: 8.0
            }
        );
        assert!(
            matches!(&physical.ops[1], Op::Text { origin, size, .. } if origin.x == 10.0 && origin.y == 12.0 && *size == 20.0)
        );
    }
}
