//! Pixel equivalence tests for incremental targets and frame blitting.
#![cfg(feature = "gpu-tests")]

use ayas_gpu::{FrameTarget, GpuContext, Renderer, image::checksum_rgba, target::OffscreenTarget};
use ayas_scene::text::FontCatalog;
use ayas_scene::{Color, Corners, DisplayList, Op, Rect, diff};

fn color(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}
fn rect(x: f32, y: f32, width: f32, height: f32, paint: Color) -> Op {
    Op::Rect {
        node: None,
        rect: Rect {
            x,
            y,
            width,
            height,
        },
        color: paint,
        radius: Corners::default(),
    }
}
fn lists() -> (DisplayList, DisplayList) {
    let base = rect(0.0, 0.0, 64.0, 48.0, color(18, 30, 42));
    let old = DisplayList {
        ops: vec![base.clone(), rect(12.0, 9.0, 25.0, 20.0, color(255, 0, 0))],
    };
    let new = DisplayList { ops: vec![base] };
    (old, new)
}

#[test]
fn damage_clears_removed_ops_and_matches_full_render() {
    let ctx = GpuContext::headless().expect("headless GPU");
    let mut renderer = Renderer::new(&ctx);
    let clear = color(3, 5, 7);
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let frame = FrameTarget::new(&ctx.device, 64, 48, format).expect("frame target");
    let (old, new) = lists();
    renderer
        .render_frame(
            &ctx,
            frame.view(),
            64,
            48,
            clear,
            &old,
            &FontCatalog::default(),
            None,
        )
        .expect("initial frame");
    let damage = diff(&old, &new);
    let stats = renderer
        .render_damage(
            &ctx,
            frame.view(),
            64,
            48,
            clear,
            &new,
            &FontCatalog::default(),
            None,
            &damage.rects,
        )
        .expect("damaged frame");
    let incremental = frame
        .read_rgba(&ctx.device, &ctx.queue)
        .expect("incremental readback");
    let (fresh, _) = renderer
        .render_frame_to_rgba(&ctx, 64, 48, clear, &new, &FontCatalog::default(), None)
        .expect("fresh full frame");
    let equal = checksum_rgba(&incremental) == checksum_rgba(&fresh);
    println!(
        "damage: checksum={:016x} equal={equal}",
        checksum_rgba(&incremental)
    );
    assert!(equal);
    assert!(stats.damage_rects > 0);
}

#[test]
fn empty_damage_preserves_pixels_and_reports_zero_rects() {
    let ctx = GpuContext::headless().expect("headless GPU");
    let mut renderer = Renderer::new(&ctx);
    let frame = FrameTarget::new(&ctx.device, 24, 16, wgpu::TextureFormat::Rgba8UnormSrgb)
        .expect("frame target");
    let list = DisplayList {
        ops: vec![rect(1.0, 2.0, 9.0, 8.0, color(200, 80, 20))],
    };
    renderer
        .render_frame(
            &ctx,
            frame.view(),
            24,
            16,
            color(10, 20, 30),
            &list,
            &FontCatalog::default(),
            None,
        )
        .expect("initial frame");
    let before = frame
        .read_rgba(&ctx.device, &ctx.queue)
        .expect("before readback");
    let stats = renderer
        .render_damage(
            &ctx,
            frame.view(),
            24,
            16,
            color(0, 0, 0),
            &list,
            &FontCatalog::default(),
            None,
            &[],
        )
        .expect("empty damage");
    let after = frame
        .read_rgba(&ctx.device, &ctx.queue)
        .expect("after readback");
    assert_eq!(before, after);
    assert_eq!(stats.damage_rects, 0);
    assert!(!stats.full_redraw);
}

#[test]
fn blit_matches_direct_render_checksum() {
    let ctx = GpuContext::headless().expect("headless GPU");
    let mut renderer = Renderer::new(&ctx);
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let frame = FrameTarget::new(&ctx.device, 64, 48, format).expect("frame target");
    let target = OffscreenTarget::with_format(&ctx.device, 64, 48, format).expect("blit target");
    let (old, _) = lists();
    let clear = color(2, 4, 6);
    renderer
        .render_frame(
            &ctx,
            frame.view(),
            64,
            48,
            clear,
            &old,
            &FontCatalog::default(),
            None,
        )
        .expect("frame render");
    renderer
        .blit_frame(&ctx, &target.view, 64, 48, frame.view(), frame.format())
        .expect("frame blit");
    let blitted = target
        .read_rgba(&ctx.device, &ctx.queue)
        .expect("blit readback");
    let (direct, _) = renderer
        .render_frame_to_rgba(&ctx, 64, 48, clear, &old, &FontCatalog::default(), None)
        .expect("direct render");
    let equal = checksum_rgba(&blitted) == checksum_rgba(&direct);
    println!(
        "blit: checksum={:016x} equal={equal}",
        checksum_rgba(&blitted)
    );
    assert!(equal);
}

#[test]
fn bgra_surface_blit_matches_bgra_direct_render() {
    let ctx = GpuContext::headless().expect("headless GPU");
    let format = wgpu::TextureFormat::Bgra8UnormSrgb;
    let mut renderer = Renderer::with_format(&ctx, format);
    let frame = FrameTarget::new(&ctx.device, 64, 48, format).expect("BGRA frame target");
    let target =
        OffscreenTarget::with_format(&ctx.device, 64, 48, format).expect("BGRA blit target");
    let direct =
        OffscreenTarget::with_format(&ctx.device, 64, 48, format).expect("BGRA direct target");
    let (list, _) = lists();
    let clear = color(2, 4, 6);
    renderer
        .render_frame(
            &ctx,
            frame.view(),
            64,
            48,
            clear,
            &list,
            &FontCatalog::default(),
            None,
        )
        .expect("BGRA frame render");
    renderer
        .blit_frame(&ctx, &target.view, 64, 48, frame.view(), frame.format())
        .expect("BGRA blit");
    renderer
        .render_frame(
            &ctx,
            &direct.view,
            64,
            48,
            clear,
            &list,
            &FontCatalog::default(),
            None,
        )
        .expect("BGRA direct render");
    let blitted = target
        .read_rgba(&ctx.device, &ctx.queue)
        .expect("BGRA blit readback");
    let expected = direct
        .read_rgba(&ctx.device, &ctx.queue)
        .expect("BGRA direct readback");
    assert_eq!(checksum_rgba(&blitted), checksum_rgba(&expected));
}
