//! Pixel clipping for incremental repaint rectangles.

use ayas_scene::Rect;

pub(super) fn pixel_damage(rects: &[Rect], width: u32, height: u32) -> Vec<Rect> {
    let viewport_width = width as f32;
    let viewport_height = height as f32;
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
            let left = rect.x.floor().clamp(0.0, viewport_width);
            let top = rect.y.floor().clamp(0.0, viewport_height);
            let right = (rect.x + rect.width).ceil().clamp(0.0, viewport_width);
            let bottom = (rect.y + rect.height).ceil().clamp(0.0, viewport_height);
            (right > left && bottom > top).then_some(Rect {
                x: left,
                y: top,
                width: right - left,
                height: bottom - top,
            })
        })
        .collect()
}
