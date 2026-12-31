//! Paint-only caret and selection geometry for text fields.

use super::TextEdit;
use ayas_scene::{
    Color, Decoration, Rect,
    text::{caret_rect, selection_rects},
};

/// Builds clipped selection and caret decorations for a text field.
pub fn field_decorations(
    edit: &TextEdit,
    rect: Rect,
    font_size: f32,
    weight: u16,
    origin: (f32, f32),
) -> Vec<Decoration> {
    let mut output = Vec::new();
    let selection_color = Color {
        r: 59,
        g: 130,
        b: 246,
        a: 90,
    };
    if let Some((start, end)) = edit.selection_range() {
        for selected in selection_rects(edit.value(), start, end, font_size, weight, rect.width) {
            if let Some(clipped) = absolute(selected, origin).intersection(rect) {
                output.push(Decoration {
                    rect: clipped,
                    color: selection_color,
                    radius: 0.0,
                });
            }
        }
    }
    let (x, y, height) = caret_rect(edit.value(), edit.cursor(), font_size, weight, rect.width);
    let caret = Rect {
        x: origin.0 + x,
        y: origin.1 + y,
        width: 2.0,
        height: height.max(1.0),
    };
    if let Some(clipped) = absolute(caret, (0.0, 0.0)).intersection(rect) {
        output.push(Decoration {
            rect: clipped,
            color: Color {
                r: 15,
                g: 23,
                b: 42,
                a: 255,
            },
            radius: 0.0,
        });
    }
    output
}
fn absolute(rect: Rect, origin: (f32, f32)) -> Rect {
    Rect {
        x: rect.x + origin.0,
        y: rect.y + origin.1,
        ..rect
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caret_and_selection_respect_content_inset() {
        let mut edit = TextEdit::new("Body");
        edit.select_all();
        let content = Rect {
            x: 109.0,
            y: 59.0,
            width: 102.0,
            height: 12.0,
        };
        let decorations = field_decorations(&edit, content, 16.0, 400, (content.x, content.y));
        assert!(decorations.len() >= 2);
        assert!(decorations[0].rect.x >= content.x);
        assert!(decorations[0].rect.y >= content.y);
        assert!(
            decorations
                .last()
                .is_some_and(|caret| caret.rect.x > content.x)
        );
        assert!(
            decorations
                .iter()
                .all(|d| d.rect.right() <= content.right() && d.rect.bottom() <= content.bottom())
        );
    }

    #[test]
    fn decorates_selection_then_caret_and_clips_to_field() {
        let mut edit = TextEdit::new("hello world");
        edit.move_home(false);
        edit.move_right(true);
        edit.move_right(true);
        let field = Rect {
            x: 10.0,
            y: 20.0,
            width: 200.0,
            height: 24.0,
        };
        let decorations = field_decorations(&edit, field, 16.0, 400, (10.0, 20.0));
        assert!(decorations.len() >= 2);
        assert_eq!(
            decorations.last().map(|d| d.color),
            Some(Color {
                r: 15,
                g: 23,
                b: 42,
                a: 255
            })
        );
        assert!(decorations.iter().all(|d| d.rect.x >= field.x
            && d.rect.right() <= field.right()
            && d.rect.y >= field.y
            && d.rect.bottom() <= field.bottom()));
    }
}
