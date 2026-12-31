//! Pure host helpers for mapping scene damage to physical pixels.

use ayas_scene::Rect;

/// Rendering path selected from the current frame and damage state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamagePath {
    /// Existing frame has no damage and can be presented without rendering.
    Skip,
    /// Render the complete frame.
    Full,
    /// Render only the damaged rectangles.
    Partial,
}

/// Selects whether a frame needs a full render, partial render, or no render.
pub fn damage_path(has_frame: bool, has_previous: bool, full: bool, empty: bool) -> DamagePath {
    if !has_frame || !has_previous || full {
        DamagePath::Full
    } else if empty {
        DamagePath::Skip
    } else {
        DamagePath::Partial
    }
}

/// Scales logical damage rectangles to clipped physical-pixel rectangles.
pub fn scale_damage_rects(rects: &[Rect], scale: f32, width: u32, height: u32) -> Vec<Rect> {
    if !scale.is_finite() || scale <= 0.0 || width == 0 || height == 0 {
        return Vec::new();
    }
    rects
        .iter()
        .filter_map(|rect| {
            if ![rect.x, rect.y, rect.width, rect.height]
                .into_iter()
                .all(f32::is_finite)
                || rect.width <= 0.0
                || rect.height <= 0.0
            {
                return None;
            }
            let left = (rect.x * scale).floor().clamp(0.0, width as f32);
            let top = (rect.y * scale).floor().clamp(0.0, height as f32);
            let right = ((rect.x + rect.width) * scale)
                .ceil()
                .clamp(0.0, width as f32);
            let bottom = ((rect.y + rect.height) * scale)
                .ceil()
                .clamp(0.0, height as f32);
            (right > left && bottom > top).then_some(Rect {
                x: left,
                y: top,
                width: right - left,
                height: bottom - top,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_clamps_and_drops_empty_damage() {
        let rects = [
            Rect {
                x: 1.2,
                y: 2.1,
                width: 3.1,
                height: 2.2,
            },
            Rect {
                x: 9.0,
                y: 9.0,
                width: 1.0,
                height: 1.0,
            },
            Rect {
                x: 2.0,
                y: 2.0,
                width: 0.0,
                height: 4.0,
            },
        ];
        assert_eq!(
            scale_damage_rects(&rects, 2.0, 10, 10),
            vec![Rect {
                x: 2.0,
                y: 4.0,
                width: 7.0,
                height: 5.0
            }]
        );
    }

    #[test]
    fn chooses_full_skip_and_partial_paths() {
        assert_eq!(damage_path(false, false, false, true), DamagePath::Full);
        assert_eq!(damage_path(true, true, true, false), DamagePath::Full);
        assert_eq!(damage_path(true, true, false, true), DamagePath::Skip);
        assert_eq!(damage_path(true, true, false, false), DamagePath::Partial);
    }
}
