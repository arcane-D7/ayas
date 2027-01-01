use super::*;

fn sample_list() -> DisplayList {
    let black = Color {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    DisplayList {
        ops: vec![
            Op::Rect {
                node: None,
                rect: Rect {
                    x: 2.0,
                    y: 3.0,
                    width: 10.0,
                    height: 12.0,
                },
                color: black,
                radius: Corners {
                    top_left: 1.0,
                    top_right: 2.0,
                    bottom_right: 3.0,
                    bottom_left: 4.0,
                },
            },
            Op::Text {
                node: None,
                origin: Point { x: 4.0, y: 8.0 },
                text: "Hi".into(),
                size: 12.0,
                weight: 400,
                color: black,
            },
            Op::Layer {
                id: 7,
                children: vec![Op::TextRun {
                    node: None,
                    origin: Point { x: 5.0, y: 6.0 },
                    size: 10.0,
                    weight: 400,
                    color: black,
                    font: crate::text::FontId(1),
                    glyphs: vec![crate::text::GlyphPosition {
                        glyph_id: 8,
                        x: 1.0,
                        y: 2.0,
                        advance: 3.0,
                    }],
                    width: 20.0,
                    height: 11.0,
                    text_preview: "x".into(),
                }],
            },
        ],
    }
}

#[test]
fn scale_two_doubles_rect_geometry_and_corner_radii() {
    let scaled = sample_list().scaled(2.0);
    assert_eq!(
        scaled.ops[0].bounds(),
        Rect {
            x: 4.0,
            y: 6.0,
            width: 20.0,
            height: 24.0
        }
    );
    assert!(
        matches!(&scaled.ops[0], Op::Rect { radius, .. } if radius.top_left == 2.0 && radius.bottom_left == 8.0)
    );
}

#[test]
fn scale_two_doubles_text_origin_and_size() {
    let scaled = sample_list().scaled(2.0);
    assert!(
        matches!(&scaled.ops[1], Op::Text { origin, size, .. } if origin.x == 8.0 && origin.y == 16.0 && *size == 24.0)
    );
}

#[test]
fn scale_two_doubles_nested_text_run_and_glyph_metrics() {
    let scaled = sample_list().scaled(2.0);
    if let Op::Layer { children, .. } = &scaled.ops[2] {
        assert!(
            matches!(&children[0], Op::TextRun { origin, size, width, height, glyphs, .. } if origin.x == 10.0 && *size == 20.0 && *width == 40.0 && *height == 22.0 && glyphs[0].x == 2.0 && glyphs[0].y == 4.0 && glyphs[0].advance == 6.0)
        );
    } else {
        assert!(scaled.ops[2].bounds().width > 0.0);
    }
}
