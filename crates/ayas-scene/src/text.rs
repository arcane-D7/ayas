//! Parley-backed text measurement and glyph shaping.

mod metrics;
pub use metrics::{caret_rect, selection_rects};

use std::sync::Arc;

use parley::fontique::Blob;
use parley::{FontContext, FontWeight, LayoutContext, PositionedLayoutItem, StyleProperty};

/// Stable index into a scene's [`FontCatalog`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FontId(pub u32);

/// Font bytes retained for downstream rasterizers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontEntry {
    /// Stable identifier.
    pub id: FontId,
    /// Resolved family label.
    pub family: String,
    /// Requested weight.
    pub weight: u16,
    /// Font file bytes.
    pub data: Arc<[u8]>,
    /// Stable FNV-1a hash of the font bytes.
    pub hash: u64,
}

/// Fonts referenced by shaped display operations.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FontCatalog {
    /// Available font entries.
    pub fonts: Vec<FontEntry>,
}

/// One shaped glyph at coordinates relative to the text box top-left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlyphPosition {
    /// Font-specific glyph identifier.
    pub glyph_id: u32,
    /// Horizontal position in logical pixels.
    pub x: f32,
    /// Baseline-relative vertical position in logical pixels.
    pub y: f32,
    /// Horizontal advance in logical pixels.
    pub advance: f32,
}

/// Shaped text metrics and positioned glyphs.
#[derive(Debug, Clone, PartialEq)]
pub struct ShapedText {
    /// Font catalog entry used for this run.
    pub font: FontId,
    /// Glyphs in visual line order.
    pub glyphs: Vec<GlyphPosition>,
    /// Maximum line advance.
    pub width: f32,
    /// Total layout height.
    pub height: f32,
    /// Number of laid out lines.
    pub lines: usize,
}

/// Reusable text engine. Parley contexts are created lazily by `Default`.
pub struct TextEngine {
    font_cx: FontContext,
    layout_cx: LayoutContext,
    catalog: FontCatalog,
    family: String,
}

impl Default for TextEngine {
    fn default() -> Self {
        let mut font_cx = FontContext::new();
        let (catalog, family) = register_system_fonts(&mut font_cx);
        Self {
            font_cx,
            layout_cx: LayoutContext::new(),
            catalog,
            family,
        }
    }
}

impl TextEngine {
    /// Creates an engine with an empty catalog for deterministic fallback tests.
    pub fn without_fonts() -> Self {
        Self {
            font_cx: FontContext::new(),
            layout_cx: LayoutContext::new(),
            catalog: FontCatalog::default(),
            family: "sans-serif".into(),
        }
    }

    /// Returns fonts retained for the scene output.
    pub fn catalog(&self) -> &FontCatalog {
        &self.catalog
    }

    /// Shape and wrap text using Parley, falling back to approximate metrics if empty.
    pub fn shape(
        &mut self,
        text: &str,
        size: f32,
        weight: u16,
        max_width: Option<f32>,
    ) -> ShapedText {
        if self.catalog.fonts.is_empty() {
            return fallback(text, size, max_width);
        }
        let mut builder = self
            .layout_cx
            .ranged_builder(&mut self.font_cx, text, 1.0, true);
        builder.push_default(StyleProperty::FontSize(size.max(1.0)));
        builder.push_default(StyleProperty::FontFamily(self.family.as_str().into()));
        builder.push_default(StyleProperty::FontWeight(FontWeight::new(f32::from(
            weight,
        ))));
        let mut layout = builder.build(text);
        layout.break_all_lines(max_width);
        let mut glyphs = Vec::new();
        for line in layout.lines() {
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(run) = item {
                    let mut x = run.offset();
                    for glyph in run.glyphs() {
                        glyphs.push(GlyphPosition {
                            glyph_id: glyph.id,
                            x,
                            y: line.metrics().baseline,
                            advance: glyph.advance,
                        });
                        x += glyph.advance;
                    }
                }
            }
        }
        if glyphs.is_empty() {
            return fallback(text, size, max_width);
        }
        ShapedText {
            font: self
                .catalog
                .fonts
                .iter()
                .min_by_key(|font| font.weight.abs_diff(weight))
                .map_or(FontId(0), |font| font.id),
            glyphs,
            width: layout.width(),
            height: layout.height(),
            lines: layout.lines().count(),
        }
    }

    /// Measure text with wrapping and optional explicit line height.
    #[allow(
        clippy::too_many_arguments,
        reason = "matches the scene text measurement API"
    )]
    pub fn measure_text(
        &mut self,
        text: &str,
        size: f32,
        weight: u16,
        max_width: Option<f32>,
        line_height: Option<f32>,
    ) -> crate::Size {
        let shaped = self.shape(text, size, weight, max_width);
        crate::Size {
            width: shaped.width,
            height: line_height.map_or(shaped.height, |line| shaped.lines as f32 * line),
        }
    }
}

fn fallback(text: &str, size: f32, max_width: Option<f32>) -> ShapedText {
    let advance = size * 0.55;
    let limit = max_width.unwrap_or(f32::INFINITY).max(0.0);
    let mut x = 0.0_f32;
    let mut y = size * 0.96;
    let mut width: f32 = 0.0;
    let mut lines = 1;
    let mut glyphs = Vec::new();
    for c in text.chars() {
        if c == '\n' || (x > 0.0 && x + advance > limit) {
            width = width.max(x);
            x = 0.0;
            y += size * 1.2;
            lines += 1;
            if c == '\n' {
                continue;
            }
        }
        glyphs.push(GlyphPosition {
            glyph_id: c as u32,
            x,
            y,
            advance,
        });
        x += advance;
    }
    width = width.max(x);
    ShapedText {
        font: FontId(0),
        glyphs,
        width,
        height: lines as f32 * size * 1.2,
        lines,
    }
}

#[cfg(target_os = "linux")]
fn system_font_candidates() -> &'static [(&'static str, &'static str, u16)] {
    &[
        (
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "DejaVu Sans",
            400,
        ),
        (
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            "DejaVu Sans",
            700,
        ),
    ]
}

#[cfg(target_os = "windows")]
fn system_font_candidates() -> &'static [(&'static str, &'static str, u16)] {
    &[
        (r"C:\Windows\Fonts\segoeui.ttf", "Segoe UI", 400),
        (r"C:\Windows\Fonts\segoeuib.ttf", "Segoe UI", 700),
        (r"C:\Windows\Fonts\arial.ttf", "Arial", 400),
        (r"C:\Windows\Fonts\arialbd.ttf", "Arial", 700),
    ]
}

#[cfg(target_os = "macos")]
fn system_font_candidates() -> &'static [(&'static str, &'static str, u16)] {
    &[
        ("/System/Library/Fonts/Supplemental/Arial.ttf", "Arial", 400),
        (
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            "Arial",
            700,
        ),
    ]
}

#[cfg(target_os = "ios")]
fn system_font_candidates() -> &'static [(&'static str, &'static str, u16)] {
    &[
        ("/System/Library/Fonts/Core/SFNS.ttf", "SF Pro", 400),
        (
            "/System/Library/Fonts/Core/SFNSRounded.ttf",
            "SF Pro Rounded",
            400,
        ),
        ("/System/Library/Fonts/Core/NewYork.ttf", "New York", 400),
        ("/System/Library/Fonts/Supplemental/Arial.ttf", "Arial", 400),
        (
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            "Arial",
            700,
        ),
    ]
}

#[cfg(target_os = "android")]
fn system_font_candidates() -> &'static [(&'static str, &'static str, u16)] {
    &[
        ("/system/fonts/Roboto-Regular.ttf", "Roboto", 400),
        ("/system/fonts/Roboto-Bold.ttf", "Roboto", 700),
        ("/system/fonts/DroidSans.ttf", "Droid Sans", 400),
        ("/system/fonts/DroidSans-Bold.ttf", "Droid Sans", 700),
    ]
}

#[cfg(not(any(
    target_os = "linux",
    target_os = "windows",
    target_os = "macos",
    target_os = "android",
    target_os = "ios"
)))]
fn system_font_candidates() -> &'static [(&'static str, &'static str, u16)] {
    &[]
}

fn register_system_fonts(font_cx: &mut FontContext) -> (FontCatalog, String) {
    let mut fonts = Vec::new();
    let mut family = None;
    for &(path, font_family, weight) in system_font_candidates() {
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        family.get_or_insert_with(|| font_family.to_owned());
        font_cx
            .collection
            .register_fonts(Blob::new(Arc::new(bytes.clone())), None);
        let data: Arc<[u8]> = bytes.into();
        let hash = data.iter().fold(0xcbf29ce484222325_u64, |h, byte| {
            (h ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        });
        fonts.push(FontEntry {
            id: FontId(fonts.len() as u32 + 1),
            family: font_family.into(),
            weight,
            data,
            hash,
        });
    }
    let family = family.unwrap_or_else(|| "sans-serif".into());
    (FontCatalog { fonts }, family)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_engine_discovers_fonts() {
        let mut engine = TextEngine::default();
        assert!(!engine.catalog().fonts.is_empty());
        let shaped = engine.shape("Hello Ayas", 16.0, 400, None);
        assert!(!shaped.glyphs.is_empty());
        assert!(
            engine
                .catalog()
                .fonts
                .iter()
                .any(|entry| entry.id == shaped.font)
        );
    }

    #[test]
    fn parley_shapes_with_monotonic_glyphs_and_wraps() {
        let mut engine = TextEngine::default();
        let shaped = engine.shape("Hello Ayas", 16.0, 400, None);
        assert!(!shaped.glyphs.is_empty());
        assert!(shaped.width > 0.0);
        assert!(shaped.glyphs.windows(2).all(|pair| pair[0].x <= pair[1].x));
        let wrapped = engine.shape(
            "Hello Ayas, this sentence wraps at a narrow width",
            16.0,
            400,
            Some(55.0),
        );
        assert!(wrapped.lines > 1);
        assert!(wrapped.height > shaped.height);
    }

    #[test]
    fn bold_font_entry_and_fallback_are_available() {
        let mut engine = TextEngine::default();
        let regular = engine.shape("Hello Ayas", 16.0, 400, None);
        let bold = engine.shape("Hello Ayas", 16.0, 700, None);
        if engine.catalog().fonts.len() > 1 {
            assert_ne!(regular.font, bold.font);
            assert_ne!(regular.width, bold.width);
        }
        let mut fallback = TextEngine::without_fonts();
        let result = fallback.shape("fallback text", 16.0, 400, None);
        assert!(!result.glyphs.is_empty());
        assert_eq!(result.font, FontId(0));
        assert!(fallback.catalog().fonts.is_empty());
    }
}
