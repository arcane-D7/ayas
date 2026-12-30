use crate::{Op, Size, build_display_list, layout_scene};
use ayas_core::Node;
use ayas_style::{StyleEngine, Theme};

#[test]
fn border_only_paints_edge_strips_and_keeps_input_text_uncovered() {
    let node = Node::element("main")
        .child(
            Node::element("input")
                .attr_text("value", "Title")
                .attr_text("class", "border w-[120px] h-[40px]")
                .build(),
        )
        .build();
    let scene = crate::build_scene(
        &node,
        &StyleEngine::new(Theme::default()),
        Size {
            width: 200.0,
            height: 80.0,
        },
    );
    let input = &scene.root.children[0];
    let layout = layout_scene(&scene);
    let rect = layout.get(input.id).unwrap_or_default();
    let display = build_display_list(&scene, &layout);
    let edge_rects = display
        .ops
        .iter()
        .filter_map(|op| match op {
            Op::Rect {
                node: Some(id),
                rect,
                ..
            } if *id == input.id => Some(*rect),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(edge_rects.len(), 4);
    let center = crate::Point {
        x: rect.x + rect.width / 2.0,
        y: rect.y + rect.height / 2.0,
    };
    assert!(edge_rects.iter().all(|edge| {
        center.x < edge.x
            || center.x > edge.right()
            || center.y < edge.y
            || center.y > edge.bottom()
    }));
    let last_border = display
        .ops
        .iter()
        .rposition(|op| matches!(op, Op::Rect { node: Some(id), .. } if *id == input.id));
    let text_clip = display.ops.iter().position(|op| matches!(op, Op::Clip { children, .. }
        if children.iter().any(|child| matches!(child, Op::TextRun { node: Some(id), text_preview, .. } if *id == input.id && text_preview == "Title"))));
    assert!(
        last_border
            .zip(text_clip)
            .is_some_and(|(border, text)| text > border)
    );
}

#[test]
fn button_text_stays_on_one_line_at_its_measured_width() {
    let node = Node::element("main")
        .child(
            Node::element("button")
                .attr_text("class", "bg-[#334155] text-[#ffffff] p-2 text-lg font-bold")
                .child("New note")
                .build(),
        )
        .build();
    let scene = crate::build_scene(
        &node,
        &StyleEngine::new(Theme::default()),
        Size {
            width: 120.0,
            height: 60.0,
        },
    );
    let display = build_display_list(&scene, &layout_scene(&scene));
    fn one_line(ops: &[Op]) -> bool {
        ops.iter().any(|op| match op {
            Op::TextRun {
                text_preview,
                glyphs,
                ..
            } if text_preview == "New note" => glyphs
                .first()
                .is_some_and(|first| glyphs.iter().all(|glyph| (glyph.y - first.y).abs() < 0.001)),
            Op::Clip { children, .. } | Op::Layer { children, .. } => one_line(children),
            _ => false,
        })
    }
    fn inherited_style(ops: &[Op]) -> bool {
        ops.iter().any(|op| match op {
            Op::TextRun {
                text_preview,
                color,
                size,
                weight,
                ..
            } if text_preview == "New note" => {
                *color
                    == crate::Color {
                        r: 255,
                        g: 255,
                        b: 255,
                        a: 255,
                    }
                    && (*size - 18.0).abs() < 0.001
                    && *weight == 700
            }
            Op::Clip { children, .. } | Op::Layer { children, .. } => inherited_style(children),
            _ => false,
        })
    }
    assert!(one_line(&display.ops));
    assert!(inherited_style(&display.ops));
}
