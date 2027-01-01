//! Ordered scene operations and deterministic FNV-1a hashing.

use crate::{Color, Corners, Point, Rect};

/// A paint-only rectangle added after normal scene operations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Decoration {
    /// Rectangle bounds in logical pixels.
    pub rect: Rect,
    /// Fill color.
    pub color: Color,
    /// Uniform corner radius.
    pub radius: f32,
}

impl From<Decoration> for Op {
    fn from(decoration: Decoration) -> Self {
        Self::Rect {
            node: None,
            rect: decoration.rect,
            color: decoration.color,
            radius: Corners {
                top_left: decoration.radius,
                top_right: decoration.radius,
                bottom_right: decoration.radius,
                bottom_left: decoration.radius,
            },
        }
    }
}

/// Stable identity of a source scene node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SceneNodeId(pub u64);

/// One paint or grouping operation in a display list.
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    /// A filled rectangle, optionally associated with a source node.
    Rect {
        /// Source node identity.
        node: Option<SceneNodeId>,
        /// Rectangle bounds.
        rect: Rect,
        /// Fill color.
        color: Color,
        /// Per-corner radius.
        radius: Corners,
    },
    /// A blurred shadow behind a rectangle.
    Shadow {
        /// Shadow geometry.
        rect: Rect,
        /// Corner radii.
        radius: Corners,
        /// Shadow color.
        color: Color,
        /// Horizontal displacement.
        offset_x: f32,
        /// Vertical displacement.
        offset_y: f32,
        /// Blur radius.
        blur: f32,
    },
    /// A text run positioned by its baseline origin.
    Text {
        /// Source node identity.
        node: Option<SceneNodeId>,
        /// Baseline origin.
        origin: Point,
        /// Text content.
        text: String,
        /// Font size.
        size: f32,
        /// Font weight.
        weight: u16,
        /// Text color.
        color: Color,
    },
    /// Shaped glyph run with a baseline origin relative to the text box.
    TextRun {
        /// Source node identity.
        node: Option<SceneNodeId>,
        /// Text box top-left origin.
        origin: Point,
        /// Font size.
        size: f32,
        /// Font weight.
        weight: u16,
        /// Text color.
        color: Color,
        /// Catalog font identifier.
        font: crate::text::FontId,
        /// Positioned glyphs relative to `origin`.
        glyphs: Vec<crate::text::GlyphPosition>,
        /// Shaped line width.
        width: f32,
        /// Shaped height.
        height: f32,
        /// Original text for diagnostics and snapshots.
        text_preview: String,
    },
    /// An image reference and destination rectangle.
    Image {
        /// Source node identity.
        node: Option<SceneNodeId>,
        /// Destination bounds.
        rect: Rect,
        /// Stable image source identifier.
        source: String,
    },
    /// Clip child operations to a rectangle.
    Clip {
        /// Clip bounds.
        rect: Rect,
        /// Nested operations.
        children: Vec<Op>,
    },
    /// Group child operations into an independently invalidatable layer.
    Layer {
        /// Stable layer identity.
        id: u64,
        /// Nested operations.
        children: Vec<Op>,
    },
}

impl Op {
    /// Return the painted bounds, including nested operations and clipping.
    pub fn bounds(&self) -> Rect {
        match self {
            Self::Rect { rect, .. } | Self::Image { rect, .. } => *rect,
            Self::Shadow {
                rect,
                offset_x,
                offset_y,
                blur,
                ..
            } => Rect {
                x: rect.x + offset_x - blur,
                y: rect.y + offset_y - blur,
                width: rect.width + blur * 2.0,
                height: rect.height + blur * 2.0,
            },
            Self::Text {
                origin, text, size, ..
            } => Rect {
                x: origin.x,
                y: origin.y - size,
                width: text.chars().count() as f32 * size * 0.6,
                height: *size,
            },
            Self::TextRun {
                origin,
                width,
                height,
                ..
            } => Rect {
                x: origin.x,
                y: origin.y,
                width: *width,
                height: *height,
            },
            Self::Clip { rect, children } => children_bounds(children)
                .and_then(|bounds| rect.intersection(bounds))
                .unwrap_or(Rect {
                    x: rect.x,
                    y: rect.y,
                    width: 0.0,
                    height: 0.0,
                }),
            Self::Layer { children, .. } => match children.as_slice() {
                [Self::Clip { rect, .. }] => *rect,
                _ => children_bounds(children).unwrap_or_default(),
            },
        }
    }
}

/// Ordered operations that describe a headless scene frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DisplayList {
    /// Operations in paint order.
    pub ops: Vec<Op>,
}

impl DisplayList {
    /// Returns a copy of this list with all geometry expressed at `scale`.
    ///
    /// Coordinates, dimensions, text metrics, glyph positions, shadows, radii,
    /// clips, and nested operations are scaled together.
    pub fn scaled(&self, scale: f32) -> Self {
        Self {
            ops: self.ops.iter().map(|op| scale_op(op, scale)).collect(),
        }
    }

    /// Union the bounds of all top-level operations, or a zero rectangle when empty.
    pub fn bounds(&self) -> Rect {
        children_bounds(&self.ops).unwrap_or_default()
    }
    /// Whether this list has no operations.
    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }
    /// Stable FNV-1a 64-bit hash over a tagged, ordered encoding of every field.
    /// Floating point fields use their exact [`f32::to_bits`] representation.
    pub fn stable_hash(&self) -> u64 {
        let mut hash = Fnv64::new();
        hash.u64(self.ops.len() as u64);
        for op in &self.ops {
            hash_op(&mut hash, op);
        }
        hash.finish()
    }
}

fn scale_op(op: &Op, scale: f32) -> Op {
    crate::display_scale::scale_op(op, scale)
}

pub(crate) fn children_bounds(ops: &[Op]) -> Option<Rect> {
    let mut iter = ops.iter();
    let first = iter.next()?.bounds();
    Some(iter.fold(first, |bounds, op| bounds.union(op.bounds())))
}

struct Fnv64(u64);
impl Fnv64 {
    fn new() -> Self {
        Self(0xcbf29ce484222325)
    }
    fn byte(&mut self, value: u8) {
        self.0 = (self.0 ^ u64::from(value)).wrapping_mul(0x100000001b3);
    }
    fn u64(&mut self, value: u64) {
        for byte in value.to_le_bytes() {
            self.byte(byte);
        }
    }
    fn f32(&mut self, value: f32) {
        self.u64(u64::from(value.to_bits()));
    }
    fn text(&mut self, value: &str) {
        self.u64(value.len() as u64);
        for byte in value.bytes() {
            self.byte(byte);
        }
    }
    fn rect(&mut self, value: Rect) {
        self.f32(value.x);
        self.f32(value.y);
        self.f32(value.width);
        self.f32(value.height);
    }
    fn point(&mut self, value: Point) {
        self.f32(value.x);
        self.f32(value.y);
    }
    fn color(&mut self, value: Color) {
        self.byte(value.r);
        self.byte(value.g);
        self.byte(value.b);
        self.byte(value.a);
    }
    fn corners(&mut self, value: Corners) {
        self.f32(value.top_left);
        self.f32(value.top_right);
        self.f32(value.bottom_right);
        self.f32(value.bottom_left);
    }
    fn node(&mut self, value: Option<SceneNodeId>) {
        match value {
            Some(node) => {
                self.byte(1);
                self.u64(node.0);
            }
            None => self.byte(0),
        }
    }
    fn finish(self) -> u64 {
        self.0
    }
}

fn hash_op(hash: &mut Fnv64, op: &Op) {
    match op {
        Op::Rect {
            node,
            rect,
            color,
            radius,
        } => hash_rect(hash, *node, *rect, *color, *radius),
        Op::Shadow { .. } => hash_shadow(hash, op),
        Op::Text { .. } => hash_text(hash, op),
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
        } => {
            hash.byte(6);
            hash.node(*node);
            hash.point(*origin);
            hash.f32(*size);
            hash.u64(u64::from(*weight));
            hash.color(*color);
            hash.u64(u64::from(font.0));
            hash.f32(*width);
            hash.f32(*height);
            hash.text(text_preview);
            hash.u64(glyphs.len() as u64);
            for glyph in glyphs {
                hash.u64(u64::from(glyph.glyph_id));
                hash.f32(glyph.x);
                hash.f32(glyph.y);
                hash.f32(glyph.advance);
            }
        }
        Op::Image { node, rect, source } => hash_image(hash, *node, *rect, source),
        Op::Clip { rect, children } => hash_group(hash, 4, *rect, children),
        Op::Layer { id, children } => {
            hash.byte(5);
            hash.u64(*id);
            hash_children(hash, children);
        }
    }
}

fn hash_rect(
    hash: &mut Fnv64,
    node: Option<SceneNodeId>,
    rect: Rect,
    color: Color,
    radius: Corners,
) {
    hash.byte(0);
    hash.node(node);
    hash.rect(rect);
    hash.color(color);
    hash.corners(radius);
}

fn hash_shadow(hash: &mut Fnv64, op: &Op) {
    if let Op::Shadow {
        rect,
        radius,
        color,
        offset_x,
        offset_y,
        blur,
    } = op
    {
        hash.byte(1);
        hash.rect(*rect);
        hash.corners(*radius);
        hash.color(*color);
        hash.f32(*offset_x);
        hash.f32(*offset_y);
        hash.f32(*blur);
    }
}

fn hash_text(hash: &mut Fnv64, op: &Op) {
    if let Op::Text {
        node,
        origin,
        text,
        size,
        weight,
        color,
    } = op
    {
        hash.byte(2);
        hash.node(*node);
        hash.point(*origin);
        hash.text(text);
        hash.f32(*size);
        hash.u64(u64::from(*weight));
        hash.color(*color);
    }
}

fn hash_image(hash: &mut Fnv64, node: Option<SceneNodeId>, rect: Rect, source: &str) {
    hash.byte(3);
    hash.node(node);
    hash.rect(rect);
    hash.text(source);
}

fn hash_group(hash: &mut Fnv64, tag: u8, rect: Rect, children: &[Op]) {
    hash.byte(tag);
    hash.rect(rect);
    hash_children(hash, children);
}

fn hash_children(hash: &mut Fnv64, children: &[Op]) {
    hash.u64(children.len() as u64);
    for op in children {
        hash_op(hash, op);
    }
}

#[cfg(test)]
#[path = "display_scaling_tests.rs"]
mod scaling_tests;
