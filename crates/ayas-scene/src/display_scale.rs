//! Recursive physical-pixel scaling for display-list operations.

use crate::{Corners, Op, Point, Rect};

pub(crate) fn scale_op(op: &Op, scale: f32) -> Op {
    match op {
        Op::Rect {
            node,
            rect,
            color,
            radius,
        } => Op::Rect {
            node: *node,
            rect: scale_rect(*rect, scale),
            color: *color,
            radius: scale_corners(*radius, scale),
        },
        Op::Shadow { .. } => scale_shadow(op, scale),
        Op::Text {
            node,
            origin,
            text,
            size,
            weight,
            color,
        } => Op::Text {
            node: *node,
            origin: scale_point(*origin, scale),
            text: text.clone(),
            size: size * scale,
            weight: *weight,
            color: *color,
        },
        Op::TextRun { .. } => scale_text_run(op, scale),
        Op::Image { node, rect, source } => Op::Image {
            node: *node,
            rect: scale_rect(*rect, scale),
            source: source.clone(),
        },
        Op::Clip { rect, children } => Op::Clip {
            rect: scale_rect(*rect, scale),
            children: scale_children(children, scale),
        },
        Op::Layer { id, children } => Op::Layer {
            id: *id,
            children: scale_children(children, scale),
        },
    }
}

fn scale_shadow(op: &Op, scale: f32) -> Op {
    match op {
        Op::Shadow {
            rect,
            radius,
            color,
            offset_x,
            offset_y,
            blur,
        } => Op::Shadow {
            rect: scale_rect(*rect, scale),
            radius: scale_corners(*radius, scale),
            color: *color,
            offset_x: offset_x * scale,
            offset_y: offset_y * scale,
            blur: blur * scale,
        },
        other => other.clone(),
    }
}

fn scale_text_run(op: &Op, scale: f32) -> Op {
    match op {
        Op::TextRun {
            node,
            origin,
            size,
            weight,
            color,
            font,
            glyphs,
            width,
            height,
            text_preview,
        } => Op::TextRun {
            node: *node,
            origin: scale_point(*origin, scale),
            size: size * scale,
            weight: *weight,
            color: *color,
            font: *font,
            glyphs: glyphs
                .iter()
                .map(|glyph| crate::text::GlyphPosition {
                    glyph_id: glyph.glyph_id,
                    x: glyph.x * scale,
                    y: glyph.y * scale,
                    advance: glyph.advance * scale,
                })
                .collect(),
            width: width * scale,
            height: height * scale,
            text_preview: text_preview.clone(),
        },
        other => other.clone(),
    }
}

fn scale_children(children: &[Op], scale: f32) -> Vec<Op> {
    children
        .iter()
        .map(|child| scale_op(child, scale))
        .collect()
}
fn scale_rect(rect: Rect, scale: f32) -> Rect {
    Rect {
        x: rect.x * scale,
        y: rect.y * scale,
        width: rect.width * scale,
        height: rect.height * scale,
    }
}
fn scale_point(point: Point, scale: f32) -> Point {
    Point {
        x: point.x * scale,
        y: point.y * scale,
    }
}
fn scale_corners(corners: Corners, scale: f32) -> Corners {
    Corners {
        top_left: corners.top_left * scale,
        top_right: corners.top_right * scale,
        bottom_right: corners.bottom_right * scale,
        bottom_left: corners.bottom_left * scale,
    }
}
