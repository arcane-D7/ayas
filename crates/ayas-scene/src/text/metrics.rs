//! Character-indexed caret and selection geometry from the shared text shaper.

use super::TextEngine;
use crate::Rect;

/// Returns the caret x, y, and line height relative to the text origin.
/// Paragraphs are shaped independently, preserving the engine's wrap width; this
/// matches painting's shaping engine while treating explicit newlines as boundaries.
pub fn caret_rect(
    text: &str,
    cursor_chars: usize,
    font_size: f32,
    weight: u16,
    wrap_width: f32,
) -> (f32, f32, f32) {
    let target = cursor_chars.min(text.chars().count());
    let mut engine = TextEngine::default();
    let mut consumed = 0;
    let mut y = 0.0;
    for (paragraph_index, paragraph) in text.split('\n').enumerate() {
        let count = paragraph.chars().count();
        if target <= consumed + count || paragraph_index + 1 == text.split('\n').count() {
            let prefix: String = paragraph
                .chars()
                .take(target.saturating_sub(consumed))
                .collect();
            let shaped = engine.shape(&prefix, font_size, weight, Some(wrap_width));
            let whole = engine.shape(paragraph, font_size, weight, Some(wrap_width));
            let line_height = line_height(
                whole.height.max(shaped.height),
                whole.lines.max(1),
                font_size,
            );
            let lines = shaped.lines.max(1);
            let x = if prefix.is_empty() {
                0.0
            } else {
                last_line_width(&shaped)
            };
            return (
                x,
                y + lines.saturating_sub(1) as f32 * line_height,
                line_height,
            );
        }
        let shaped = engine.shape(paragraph, font_size, weight, Some(wrap_width));
        y += shaped.height.max(font_size * 1.2);
        consumed += count + 1;
    }
    (0.0, y, font_size.max(1.0) * 1.2)
}

/// Returns character-indexed selection rectangles, one per visual line segment.
/// Explicit paragraphs are shaped independently with the same wrap width as painting.
#[allow(
    clippy::too_many_arguments,
    reason = "matches the public text metric contract"
)]
pub fn selection_rects(
    text: &str,
    start_chars: usize,
    end_chars: usize,
    font_size: f32,
    weight: u16,
    wrap_width: f32,
) -> Vec<Rect> {
    let start = start_chars.min(end_chars).min(text.chars().count());
    let end = start_chars.max(end_chars).min(text.chars().count());
    if start == end {
        return Vec::new();
    }
    let mut result = Vec::new();
    let mut engine = TextEngine::default();
    let mut global = 0;
    let mut y = 0.0;
    for paragraph in text.split('\n') {
        let chars: Vec<char> = paragraph.chars().collect();
        let shaped = engine.shape(paragraph, font_size, weight, Some(wrap_width));
        let lh = line_height(shaped.height, shaped.lines.max(1), font_size);
        let local_start = start.saturating_sub(global).min(chars.len());
        let local_end = end.saturating_sub(global).min(chars.len());
        if local_start < local_end {
            let mut segment: Option<(f32, f32, f32)> = None;
            for index in local_start..local_end {
                let left =
                    prefix_position(&mut engine, &chars, index, font_size, weight, wrap_width);
                let right = prefix_position(
                    &mut engine,
                    &chars,
                    index + 1,
                    font_size,
                    weight,
                    wrap_width,
                );
                let (line_a, x_a) = left;
                let (line_b, x_b) = right;
                if line_a != line_b {
                    push_segment(&mut result, segment.take(), y, lh);
                }
                if segment.is_none() || segment.is_some_and(|(line, _, _)| line != line_a as f32) {
                    push_segment(&mut result, segment.take(), y, lh);
                    segment = Some((line_a as f32, x_a, x_b));
                } else if let Some((line, x0, _)) = segment {
                    segment = Some((line, x0, x_b));
                }
            }
            push_segment(&mut result, segment, y, lh);
        }
        y += shaped.height.max(font_size * 1.2);
        global += chars.len() + 1;
    }
    result
}

#[allow(
    clippy::too_many_arguments,
    reason = "keeps character-prefix shaping inputs explicit"
)]
fn prefix_position(
    engine: &mut TextEngine,
    chars: &[char],
    end: usize,
    size: f32,
    weight: u16,
    width: f32,
) -> (usize, f32) {
    let prefix: String = chars.iter().take(end).collect();
    let shaped = engine.shape(&prefix, size, weight, Some(width));
    (shaped.lines.saturating_sub(1), last_line_width(&shaped))
}
fn last_line_width(shaped: &super::ShapedText) -> f32 {
    let last_y = shaped
        .glyphs
        .iter()
        .map(|glyph| glyph.y)
        .fold(0.0, f32::max);
    shaped
        .glyphs
        .iter()
        .filter(|glyph| (glyph.y - last_y).abs() < f32::EPSILON)
        .map(|glyph| glyph.x + glyph.advance)
        .fold(0.0, f32::max)
        .min(shaped.width.max(0.0))
}
fn line_height(height: f32, lines: usize, size: f32) -> f32 {
    (height / lines as f32).max(size.max(1.0))
}
fn push_segment(output: &mut Vec<Rect>, segment: Option<(f32, f32, f32)>, y: f32, height: f32) {
    if let Some((line, x0, x1)) = segment {
        output.push(Rect {
            x: x0.min(x1),
            y: y + line * height,
            width: (x1 - x0).abs(),
            height,
        });
    }
}

#[cfg(test)]
mod metric_tests {
    use super::*;

    #[test]
    fn caret_and_selection_follow_prefix_and_newline() {
        let start = caret_rect("abc\ndef", 0, 16.0, 400, 200.0);
        let after = caret_rect("abc\ndef", 2, 16.0, 400, 200.0);
        let next_line = caret_rect("abc\ndef", 4, 16.0, 400, 200.0);
        assert!(after.0 > start.0);
        assert!(next_line.1 > start.1);
        assert!(selection_rects("abc", 1, 1, 16.0, 400, 200.0).is_empty());
        let across = selection_rects("ab\ncd", 1, 4, 16.0, 400, 200.0);
        assert!(across.len() >= 2);
        let wrapped = selection_rects("alpha beta gamma delta", 1, 20, 16.0, 400, 55.0);
        assert!(wrapped.len() >= 2, "{wrapped:?}");
    }
}
