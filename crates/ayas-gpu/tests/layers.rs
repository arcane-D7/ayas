#![cfg(feature = "gpu-tests")]

//! Pixel and cache proofs for offscreen layers.
use ayas_gpu::{FrameTarget, GpuContext, Renderer, image::checksum_rgba};
use ayas_scene::{Color, Corners, DisplayList, Op, Rect};

fn color(r: u8, g: u8, b: u8) -> Color {
    Color { r, g, b, a: 255 }
}
fn rect(bounds: Rect, paint: Color) -> Op {
    Op::Rect {
        node: None,
        rect: bounds,
        color: paint,
        radius: Corners::default(),
    }
}
fn pixel(data: &[u8], width: usize, x: usize, y: usize) -> [u8; 4] {
    let i = (y * width + x) * 4;
    [data[i], data[i + 1], data[i + 2], data[i + 3]]
}

#[test]
fn caches_and_invalidates_layers() {
    let context = GpuContext::headless().expect("headless GPU adapter");
    println!(
        "GPU adapter: {} ({:?}, {:?})",
        context.adapter_info.name, context.adapter_info.backend, context.adapter_info.device_type
    );
    let make_list = |paint| DisplayList {
        ops: vec![Op::Layer {
            id: 1,
            children: vec![rect(
                Rect {
                    x: 20.0,
                    y: 20.0,
                    width: 40.0,
                    height: 30.0,
                },
                paint,
            )],
        }],
    };
    let mut renderer = Renderer::new(&context);
    let (first, a) = renderer
        .render_to_rgba(
            &context,
            100,
            80,
            color(255, 255, 255),
            &make_list(color(255, 0, 0)),
        )
        .expect("first layer frame");
    assert_eq!(a.layers_rendered, 1);
    assert_eq!(a.layers_cached, 0);
    assert_eq!(pixel(&first, 100, 30, 30), [255, 0, 0, 255]);
    assert_eq!(pixel(&first, 100, 5, 5), [255, 255, 255, 255]);
    let (second, b) = renderer
        .render_to_rgba(
            &context,
            100,
            80,
            color(255, 255, 255),
            &make_list(color(255, 0, 0)),
        )
        .expect("cached layer frame");
    assert_eq!(b.layers_rendered, 0);
    assert_eq!(b.layers_cached, 1);
    assert_eq!(pixel(&second, 100, 30, 30), [255, 0, 0, 255]);
    let (changed, c) = renderer
        .render_to_rgba(
            &context,
            100,
            80,
            color(255, 255, 255),
            &make_list(color(0, 0, 255)),
        )
        .expect("invalidated layer frame");
    assert_eq!(c.layers_rendered, 1);
    assert_eq!(pixel(&changed, 100, 30, 30), [0, 0, 255, 255]);
    println!(
        "layer cache rgba checksum: {:016x}",
        checksum_rgba(&changed)
    );
}

#[test]
fn composites_nested_layers() {
    let context = GpuContext::headless().expect("headless GPU adapter");
    let list = DisplayList {
        ops: vec![Op::Layer {
            id: 11,
            children: vec![
                Op::Layer {
                    id: 12,
                    children: vec![rect(
                        Rect {
                            x: 25.0,
                            y: 25.0,
                            width: 20.0,
                            height: 20.0,
                        },
                        color(0, 255, 0),
                    )],
                },
                rect(
                    Rect {
                        x: 55.0,
                        y: 25.0,
                        width: 20.0,
                        height: 20.0,
                    },
                    color(255, 0, 0),
                ),
            ],
        }],
    };
    let mut renderer = Renderer::new(&context);
    let (pixels, stats) = renderer
        .render_to_rgba(&context, 100, 80, color(255, 255, 255), &list)
        .expect("nested layer frame");
    assert_eq!(stats.layers_rendered, 2);
    assert_eq!(pixel(&pixels, 100, 30, 30), [0, 255, 0, 255]);
    assert_eq!(pixel(&pixels, 100, 60, 30), [255, 0, 0, 255]);
    assert_eq!(pixel(&pixels, 100, 5, 5), [255, 255, 255, 255]);
    println!(
        "nested layer rgba checksum: {:016x}",
        checksum_rgba(&pixels)
    );
}

#[test]
fn blends_transparent_layer_over_parent() {
    let context = GpuContext::headless().expect("headless GPU adapter");
    let background = rect(
        Rect {
            x: 0.0,
            y: 0.0,
            width: 80.0,
            height: 60.0,
        },
        color(255, 255, 255),
    );
    let translucent = Op::Rect {
        node: None,
        rect: Rect {
            x: 15.0,
            y: 15.0,
            width: 30.0,
            height: 25.0,
        },
        color: Color {
            r: 255,
            g: 0,
            b: 0,
            a: 128,
        },
        radius: Corners::default(),
    };
    let list = DisplayList {
        ops: vec![
            background,
            Op::Layer {
                id: 20,
                children: vec![translucent],
            },
        ],
    };
    let mut renderer = Renderer::new(&context);
    let (pixels, stats) = renderer
        .render_to_rgba(&context, 80, 60, color(0, 0, 0), &list)
        .expect("alpha layer composition");
    let mixed = pixel(&pixels, 80, 25, 25);
    assert!(
        (mixed[0] as i16 - 255).abs() <= 3
            && (mixed[1] as i16 - 187).abs() <= 4
            && (mixed[2] as i16 - 187).abs() <= 4,
        "unexpected alpha composite {mixed:?}"
    );
    assert_eq!(stats.layers_rendered, 1);
    println!("layer alpha rgba checksum: {:016x}", checksum_rgba(&pixels));
}

#[test]
fn cached_layer_is_reused_during_damaged_frame() {
    let context = GpuContext::headless().expect("headless GPU adapter");
    let list = DisplayList {
        ops: vec![Op::Layer {
            id: 91,
            children: vec![rect(
                Rect {
                    x: 8.0,
                    y: 8.0,
                    width: 20.0,
                    height: 18.0,
                },
                color(30, 180, 90),
            )],
        }],
    };
    let mut renderer = Renderer::new(&context);
    let frame = FrameTarget::new(&context.device, 40, 32, wgpu::TextureFormat::Rgba8UnormSrgb)
        .expect("frame target");
    renderer
        .render_frame(
            &context,
            frame.view(),
            40,
            32,
            color(0, 0, 0),
            &list,
            &ayas_scene::text::FontCatalog::default(),
            None,
        )
        .expect("initial layer frame");
    let stats = renderer
        .render_damage(
            &context,
            frame.view(),
            40,
            32,
            color(0, 0, 0),
            &list,
            &ayas_scene::text::FontCatalog::default(),
            None,
            &[Rect {
                x: 7.0,
                y: 7.0,
                width: 22.0,
                height: 20.0,
            }],
        )
        .expect("damaged layer frame");
    println!(
        "damage layer cache: cached={} rendered={}",
        stats.layers_cached, stats.layers_rendered
    );
    assert!(stats.layers_cached >= 1);
    assert_eq!(stats.layers_rendered, 0);
}
