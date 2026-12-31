//! Physical and logical pixel conversion helpers.

/// Converts physical pixels to logical pixels using a positive density scale.
/// Invalid or non-positive scales fall back to 1.0.
pub fn logical_pixels(physical: u32, density: f32) -> f32 {
    let scale = if density.is_finite() && density > 0.0 {
        density
    } else {
        1.0
    };
    physical as f32 / scale
}

#[cfg(test)]
mod tests {
    use super::logical_pixels;

    #[test]
    fn converts_physical_pixels_at_density_scale() {
        assert_eq!(logical_pixels(400, 2.0), 200.0);
    }

    #[test]
    fn uses_one_for_invalid_density() {
        assert_eq!(logical_pixels(40, 0.0), 40.0);
    }
}
