#![cfg(feature = "gpu-tests")]

//! Headless GPU integration tests with real pixel readback.

use ayas_gpu::{GpuContext, Renderer, pipeline::Instance};
use ayas_scene::{Color, Corners, DisplayList, Op, Rect};

fn color(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color { r, g, b, a }
}
fn rect(bounds: Rect, color: Color, radius: Corners) -> Op {
    Op::Rect {
        node: None,
        rect: bounds,
        color,
        radius,
    }
}
fn pixel(bytes: &[u8], width: usize, x: usize, y: usize) -> [u8; 4] {
    let at = (y * width + x) * 4;
    [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]
}
fn near(actual: [u8; 4], expected: [u8; 4], tolerance: i16) {
    for (got, want) in actual.into_iter().zip(expected) {
        assert!(
            (i16::from(got) - i16::from(want)).abs() <= tolerance,
            "pixel {actual:?}, expected {expected:?}"
        );
    }
}

#[test]
fn renders_shapes_clips_and_alpha_on_headless_adapter() {
    let context = GpuContext::headless()
        .unwrap_or_else(|error| panic!("headless adapter unavailable: {error}"));
    eprintln!(
        "GPU adapter: {} ({:?}, {:?})",
        context.adapter_info.name, context.adapter_info.backend, context.adapter_info.device_type
    );
    let mut renderer = Renderer::new(&context);
    let clear = color(0, 0, 0, 255);
    let solid = DisplayList {
        ops: vec![rect(
            Rect {
                x: 4.0,
                y: 4.0,
                width: 16.0,
                height: 16.0,
            },
            color(255, 0, 0, 255),
            Corners::default(),
        )],
    };
    let (image, stats) = renderer
        .render_to_rgba(&context, 32, 32, clear, &solid)
        .unwrap();
    near(pixel(&image, 32, 10, 10), [255, 0, 0, 255], 2);
    near(pixel(&image, 32, 1, 1), [0, 0, 0, 255], 2);
    assert_eq!(stats.rects, 1);

    let rounded = DisplayList {
        ops: vec![rect(
            Rect {
                x: 4.0,
                y: 4.0,
                width: 20.0,
                height: 20.0,
            },
            color(0, 255, 0, 255),
            Corners {
                top_left: 10.0,
                top_right: 10.0,
                bottom_right: 10.0,
                bottom_left: 10.0,
            },
        )],
    };
    let (image, _) = renderer
        .render_to_rgba(&context, 32, 32, clear, &rounded)
        .unwrap();
    near(pixel(&image, 32, 5, 5), [0, 0, 0, 255], 2);
    near(pixel(&image, 32, 14, 14), [0, 255, 0, 255], 2);

    let border = Instance::from_rect(
        Rect {
            x: 4.0,
            y: 4.0,
            width: 20.0,
            height: 20.0,
        },
        color(0, 255, 0, 255),
        [0.0; 4],
    )
    .with_border(3.0, color(255, 0, 0, 255));
    let (image, _) = renderer
        .render_instances_to_rgba(&context, 32, 32, clear, &[border])
        .unwrap();
    near(pixel(&image, 32, 5, 12), [255, 0, 0, 255], 3);
    near(pixel(&image, 32, 12, 12), [0, 255, 0, 255], 3);

    let clipped = DisplayList {
        ops: vec![Op::Clip {
            rect: Rect {
                x: 0.0,
                y: 0.0,
                width: 8.0,
                height: 32.0,
            },
            children: vec![rect(
                Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 32.0,
                    height: 32.0,
                },
                color(0, 0, 255, 255),
                Corners::default(),
            )],
        }],
    };
    let (image, _) = renderer
        .render_to_rgba(&context, 32, 32, clear, &clipped)
        .unwrap();
    near(pixel(&image, 32, 4, 10), [0, 0, 255, 255], 2);
    near(pixel(&image, 32, 12, 10), [0, 0, 0, 255], 2);

    let alpha = DisplayList {
        ops: vec![rect(
            Rect {
                x: 0.0,
                y: 0.0,
                width: 32.0,
                height: 32.0,
            },
            color(255, 0, 0, 128),
            Corners::default(),
        )],
    };
    let (image, _) = renderer
        .render_to_rgba(&context, 32, 32, color(0, 0, 255, 255), &alpha)
        .unwrap();
    near(pixel(&image, 32, 16, 16), [188, 0, 187, 255], 4);
}
