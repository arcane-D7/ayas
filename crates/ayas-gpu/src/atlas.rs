//! CPU glyph rasterization and shelf-packed alpha atlas bookkeeping.

use std::collections::HashMap;

use ayas_scene::text::{FontCatalog, FontId};
use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source, image::Content},
};

/// Stable key for a rasterized font glyph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GlyphKey {
    /// Scene font catalog identifier.
    pub font_id: u32,
    /// Font-specific glyph identifier.
    pub glyph_id: u32,
    /// Font size rounded to sixteenths of a pixel.
    pub size_q: u32,
}

impl GlyphKey {
    /// Quantizes a finite positive font size to 1/16-pixel units.
    pub fn new(font_id: u32, glyph_id: u32, size: f32) -> Self {
        let size_q = if size.is_finite() && size > 0.0 {
            (size * 16.0).round().clamp(1.0, u32::MAX as f32) as u32
        } else {
            1
        };
        Self {
            font_id,
            glyph_id,
            size_q,
        }
    }
}

/// Atlas rectangle and baseline placement for one glyph.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphEntry {
    /// Normalized atlas coordinates `[u0, v0, u1, v1]`.
    pub uv: [f32; 4],
    /// Raster width in pixels.
    pub width: u32,
    /// Raster height in pixels.
    pub height: u32,
    /// Horizontal bitmap offset from the glyph origin.
    pub left: i32,
    /// Vertical bitmap offset from the glyph baseline.
    pub top: i32,
    /// Advance in logical pixels.
    pub advance: f32,
}

/// Alpha glyph atlas using a shelf packer. A full atlas clears all cached entries.
pub struct GlyphAtlas {
    /// Atlas dimension, square in pixels.
    pub size: u32,
    /// CPU alpha pixels in row-major order.
    pub pixels: Vec<u8>,
    /// Rasterized glyph entries.
    pub cache: HashMap<GlyphKey, GlyphEntry>,
    x: u32,
    y: u32,
    shelf_h: u32,
    scaler: ScaleContext,
    /// Number of glyphs rasterized since construction.
    pub rasterizations: usize,
}

impl Default for GlyphAtlas {
    fn default() -> Self {
        Self::new(1024)
    }
}

impl GlyphAtlas {
    /// Creates an empty square atlas. Dimensions are clamped to at least 1.
    pub fn new(size: u32) -> Self {
        let size = size.max(1);
        Self {
            size,
            pixels: vec![0; (size * size) as usize],
            cache: HashMap::new(),
            x: 0,
            y: 0,
            shelf_h: 0,
            scaler: ScaleContext::new(),
            rasterizations: 0,
        }
    }

    /// Finds or rasterizes a glyph, returning `None` for absent fonts or invalid glyphs.
    pub fn get_or_rasterize(
        &mut self,
        catalog: &FontCatalog,
        key: GlyphKey,
        advance: f32,
    ) -> Option<GlyphEntry> {
        if let Some(entry) = self.cache.get(&key) {
            return Some(*entry);
        }
        let font = catalog
            .fonts
            .iter()
            .find(|font| font.id == FontId(key.font_id))?;
        let font_ref = FontRef::from_index(&font.data, 0)?;
        let size = key.size_q as f32 / 16.0;
        let mut scaler = self.scaler.builder(font_ref).size(size).build();
        let glyph_id = u16::try_from(key.glyph_id).ok()?;
        let image = Render::new(&[Source::Outline]).render(&mut scaler, glyph_id)?;
        if image.content != Content::Mask {
            return None;
        }
        let width = image.placement.width;
        let height = image.placement.height;
        if width == 0 || height == 0 || width > self.size || height > self.size {
            return None;
        }
        let (x, y) = self.allocate(width, height)?;
        for row in 0..height as usize {
            let dst = ((y as usize + row) * self.size as usize) + x as usize;
            let src = row * width as usize;
            self.pixels[dst..dst + width as usize]
                .copy_from_slice(&image.data[src..src + width as usize]);
        }
        let entry = GlyphEntry {
            uv: [
                x as f32 / self.size as f32,
                y as f32 / self.size as f32,
                (x + width) as f32 / self.size as f32,
                (y + height) as f32 / self.size as f32,
            ],
            width,
            height,
            left: image.placement.left,
            top: image.placement.top,
            advance,
        };
        self.cache.insert(key, entry);
        self.rasterizations += 1;
        Some(entry)
    }

    fn allocate(&mut self, width: u32, height: u32) -> Option<(u32, u32)> {
        if self.x + width > self.size {
            self.x = 0;
            self.y += self.shelf_h;
            self.shelf_h = 0;
        }
        if self.y + height > self.size {
            // Simple deterministic eviction: clear and repack on full.
            self.cache.clear();
            self.pixels.fill(0);
            self.x = 0;
            self.y = 0;
            self.shelf_h = 0;
        }
        if width > self.size || height > self.size {
            return None;
        }
        let at = (self.x, self.y);
        self.x += width;
        self.shelf_h = self.shelf_h.max(height);
        Some(at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_quantizes_and_packer_resets() {
        assert_eq!(GlyphKey::new(1, 2, 10.02), GlyphKey::new(1, 2, 10.0));
        let mut atlas = GlyphAtlas::new(4);
        assert_eq!(atlas.allocate(3, 3), Some((0, 0)));
        assert_eq!(atlas.allocate(3, 3), Some((0, 0)));
        assert!(atlas.cache.is_empty());
    }

    #[test]
    fn missing_font_is_graceful() {
        let mut atlas = GlyphAtlas::new(64);
        assert!(
            atlas
                .get_or_rasterize(&FontCatalog::default(), GlyphKey::new(99, 1, 12.0), 5.0)
                .is_none()
        );
    }
}
