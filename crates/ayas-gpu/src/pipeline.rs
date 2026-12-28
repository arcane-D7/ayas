use ayas_scene::{Color, Op, Rect};
use bytemuck::{Pod, Zeroable};

/// One GPU instance of a rounded rectangle.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Instance {
    /// Rectangle in pixel coordinates: x, y, width, height.
    pub rect: [f32; 4],
    /// Linear-light premultiplied-compatible fill RGBA values.
    pub color: [f32; 4],
    /// Corner radii in top-left, top-right, bottom-right, bottom-left order.
    pub radius: [f32; 4],
    /// Border width followed by border RGBA in linear-light values.
    pub border: [f32; 4],
}

impl Instance {
    /// Converts a scene rectangle and its sRGBA color into a fill instance.
    pub fn from_rect(rect: Rect, color: Color, radius: [f32; 4]) -> Self {
        Self {
            rect: [rect.x, rect.y, rect.width, rect.height],
            color: linear_color(color),
            radius,
            border: [0.0, 0.0, 0.0, 0.0],
        }
    }

    /// Adds an inside border using an sRGBA color.
    pub fn with_border(mut self, width: f32, color: Color) -> Self {
        let rgba = linear_color(color);
        self.border = [width.max(0.0), rgba[0], rgba[1], rgba[2]];
        self.color[3] = self.color[3].max(rgba[3]);
        self
    }
}

/// Converts an sRGBA color to linear-light channels for an sRGB attachment.
pub fn linear_color(color: Color) -> [f32; 4] {
    let channel = |value: u8| {
        let srgb = f32::from(value) / 255.0;
        if srgb <= 0.04045 {
            srgb / 12.92
        } else {
            ((srgb + 0.055) / 1.055).powf(2.4)
        }
    };
    [
        channel(color.r),
        channel(color.g),
        channel(color.b),
        f32::from(color.a) / 255.0,
    ]
}

pub(crate) fn from_op(op: &Op) -> Option<Instance> {
    if let Op::Rect {
        rect,
        color,
        radius,
        ..
    } = op
    {
        Some(Instance::from_rect(
            *rect,
            *color,
            [
                radius.top_left,
                radius.top_right,
                radius.bottom_right,
                radius.bottom_left,
            ],
        ))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_srgb_and_builds_geometry() {
        let instance = Instance::from_rect(
            Rect {
                x: 2.0,
                y: 3.0,
                width: 4.0,
                height: 5.0,
            },
            Color {
                r: 255,
                g: 0,
                b: 0,
                a: 255,
            },
            [1.0; 4],
        );
        assert_eq!(instance.rect, [2.0, 3.0, 4.0, 5.0]);
        assert_eq!(instance.color, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(instance.border[0], 0.0);
    }
}
