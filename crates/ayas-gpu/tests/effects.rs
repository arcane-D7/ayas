#![cfg(feature = "gpu-tests")]

//! Pixel proofs for scene-shaped GPU text.
use std::fs;

use ayas_gpu::{GpuContext, Renderer, image::checksum_rgba};
use ayas_scene::{Color, Corners, DisplayList, Op, Point, Rect, text::TextEngine};

fn color(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color { r, g, b, a }
}

#[test]
fn renders_text_with_glyph_atlas() {
    let context = GpuContext::headless().expect("headless GPU adapter");
    println!(
        "GPU adapter: {} ({:?}, {:?})",
        context.adapter_info.name, context.adapter_info.backend, context.adapter_info.device_type
    );
    let font_path = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf";
    assert!(
        !fs::read(font_path)
            .expect("DejaVuSans.ttf available")
            .is_empty()
    );
    let mut engine = TextEngine::default();
    let shaped = engine.shape("Hello Ayas", 24.0, 400, None);
    let catalog = engine.catalog().clone();
    assert!(
        !catalog.fonts.is_empty(),
        "TextEngine retained DejaVu font bytes"
    );
    let make_run = |font| Op::TextRun {
        node: None,
        origin: Point { x: 12.0, y: 10.0 },
        size: 24.0,
        weight: 400,
        color: color(0, 0, 0, 255),
        font,
        glyphs: shaped.glyphs.clone(),
        width: shaped.width,
        height: shaped.height,
        text_preview: "Hello Ayas".into(),
    };
    let list = DisplayList {
        ops: vec![make_run(shaped.font)],
    };
    let mut renderer = Renderer::new(&context);
    let (pixels, stats) = renderer
        .render_frame_to_rgba(
            &context,
            240,
            80,
            color(255, 255, 255, 255),
            &list,
            &catalog,
            None,
        )
        .expect("render text");
    let dark = pixels
        .chunks_exact(4)
        .enumerate()
        .filter(|(index, rgba)| {
            let x = index % 240;
            let y = index / 240;
            rgba[0] < 200 && x >= 7 && x <= 140 && y >= 5 && y <= 55
        })
        .count();
    assert!(dark > 100, "expected visible text, got {dark} dark pixels");
    let escaped = pixels.chunks_exact(4).enumerate().any(|(index, rgba)| {
        let x = index % 240;
        let y = index / 240;
        (x < 7 || x > 140 || y < 5 || y > 55) && rgba != [255, 255, 255, 255]
    });
    assert!(!escaped, "text escaped its 5px safety margin");
    assert!(stats.text_glyphs > 0);
    println!("text rgba checksum: {:016x}", checksum_rgba(&pixels));

    let entry_count = renderer.atlas_entry_count();
    let (_, second) = renderer
        .render_frame_to_rgba(
            &context,
            240,
            80,
            color(255, 255, 255, 255),
            &list,
            &catalog,
            None,
        )
        .expect("repeat render");
    assert!(second.text_glyphs > 0);
    assert_eq!(
        renderer.atlas_entry_count(),
        entry_count,
        "second render reuses atlas entries"
    );

    let missing = DisplayList {
        ops: vec![make_run(ayas_scene::text::FontId(999))],
    };
    let (blank, missing_stats) = renderer
        .render_frame_to_rgba(
            &context,
            240,
            80,
            color(255, 255, 255, 255),
            &missing,
            &catalog,
            None,
        )
        .expect("missing font is graceful");
    assert!(missing_stats.missing_glyphs > 0);
    assert!(
        blank
            .chunks_exact(4)
            .all(|rgba| rgba == [255, 255, 255, 255])
    );
}

fn pixel(data: &[u8], width: usize, x: usize, y: usize) -> [u8; 4] {
    let i = (y * width + x) * 4;
    [data[i], data[i + 1], data[i + 2], data[i + 3]]
}

#[test]
fn renders_shadow_with_soft_edges() {
    let context = GpuContext::headless().expect("headless GPU adapter");
    let mut renderer = Renderer::new(&context);
    let list = DisplayList {
        ops: vec![Op::Shadow {
            rect: Rect {
                x: 30.0,
                y: 20.0,
                width: 50.0,
                height: 30.0,
            },
            radius: Corners {
                top_left: 6.0,
                top_right: 6.0,
                bottom_right: 6.0,
                bottom_left: 6.0,
            },
            color: color(0, 0, 0, 204),
            offset_x: 0.0,
            offset_y: 0.0,
            blur: 10.0,
        }],
    };
    let (pixels, stats) = renderer
        .render_frame_to_rgba(
            &context,
            120,
            80,
            color(255, 255, 255, 255),
            &list,
            &ayas_scene::text::FontCatalog::default(),
            None,
        )
        .expect("render shadow");
    let center = pixel(&pixels, 120, 55, 35)[0];
    let edge = pixel(&pixels, 120, 25, 35)[0];
    let far = pixel(&pixels, 120, 5, 5)[0];
    assert!(center < 200, "center should darken, got {center}");
    assert!(
        (far as i16 - 255).abs() <= 2,
        "far pixel should remain white, got {far}"
    );
    assert!(
        center < edge && edge < 250,
        "soft edge should be intermediate: center={center}, edge={edge}"
    );
    assert_eq!(stats.shadows, 1);
    println!("shadow rgba checksum: {:016x}", checksum_rgba(&pixels));
}

#[test]
fn renders_textures_with_nearest_sampling() {
    let context = GpuContext::headless().expect("headless GPU adapter");
    let mut renderer = Renderer::new(&context);
    let mut textures = ayas_gpu::image::TextureStore::default();
    assert!(
        textures
            .insert(
                "quadrants",
                2,
                2,
                vec![
                    255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255
                ]
            )
            .is_ok()
    );
    let list = DisplayList {
        ops: vec![
            Op::Image {
                node: None,
                rect: Rect {
                    x: 10.0,
                    y: 10.0,
                    width: 40.0,
                    height: 40.0,
                },
                source: "quadrants".into(),
            },
            Op::Image {
                node: None,
                rect: Rect {
                    x: 70.0,
                    y: 10.0,
                    width: 20.0,
                    height: 20.0,
                },
                source: "missing".into(),
            },
        ],
    };
    let (pixels, stats) = renderer
        .render_frame_to_rgba(
            &context,
            100,
            70,
            color(255, 255, 255, 255),
            &list,
            &ayas_scene::text::FontCatalog::default(),
            Some(&textures),
        )
        .expect("render nearest image");
    assert_eq!(pixel(&pixels, 100, 11, 11), [255, 0, 0, 255]);
    assert_eq!(pixel(&pixels, 100, 30, 11), [0, 255, 0, 255]);
    assert_eq!(pixel(&pixels, 100, 11, 30), [0, 0, 255, 255]);
    assert_eq!(pixel(&pixels, 100, 45, 45), [255, 255, 255, 255]);
    assert_eq!(stats.images, 1);
    assert_eq!(stats.missing_images, 1);
    assert_eq!(pixel(&pixels, 100, 75, 15), [255, 255, 255, 255]);
    println!("image rgba checksum: {:016x}", checksum_rgba(&pixels));
}
