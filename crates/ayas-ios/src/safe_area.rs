//! Conversion of UIKit-style safe-area insets into logical pixels.

use ayas_platform::SafeArea;

/// Four edge insets measured in UIKit points.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PointInsets {
    /// Top edge inset in points.
    pub top: f32,
    /// Right edge inset in points.
    pub right: f32,
    /// Bottom edge inset in points.
    pub bottom: f32,
    /// Left edge inset in points.
    pub left: f32,
}

/// Converts nonnegative point insets to logical Ayas pixels.
pub fn safe_area(insets: PointInsets, scale: f32) -> SafeArea {
    let scale = crate::input::logical_scale(scale);
    let convert = |value: f32| f64::from(value.max(0.0) / scale) as f32;
    SafeArea {
        top: convert(insets.top),
        right: convert(insets.right),
        bottom: convert(insets.bottom),
        left: convert(insets.left),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_and_clamps_safe_area_insets() {
        assert_eq!(
            safe_area(
                PointInsets {
                    top: 10.0,
                    right: 4.0,
                    bottom: 8.0,
                    left: -2.0
                },
                2.0
            ),
            SafeArea {
                top: 5.0,
                right: 2.0,
                bottom: 4.0,
                left: 0.0
            }
        );
    }
}
