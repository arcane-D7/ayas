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

/// Converts UIEdgeInsets, already measured in UIKit points, to logical pixels.
pub fn safe_area_points(insets: PointInsets) -> SafeArea {
    let clamp = |value: f32| value.max(0.0);
    SafeArea {
        top: clamp(insets.top),
        right: clamp(insets.right),
        bottom: clamp(insets.bottom),
        left: clamp(insets.left),
    }
}

/// Converts nonnegative physical insets to logical Ayas pixels.
pub fn safe_area(insets: PointInsets, scale: f32) -> SafeArea {
    let scale = crate::input::logical_scale(scale);
    safe_area_points(PointInsets {
        top: insets.top / scale,
        right: insets.right / scale,
        bottom: insets.bottom / scale,
        left: insets.left / scale,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_ui_edge_insets_in_logical_points_and_clamps_negatives() {
        assert_eq!(
            safe_area_points(PointInsets {
                top: 20.0,
                right: 3.0,
                bottom: 1.0,
                left: -1.0
            }),
            SafeArea {
                top: 20.0,
                right: 3.0,
                bottom: 1.0,
                left: 0.0
            }
        );
    }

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
