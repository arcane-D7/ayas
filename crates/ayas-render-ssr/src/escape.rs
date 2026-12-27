//! HTML escaping for text and attribute values.

use std::fmt;

/// Escapes text content: `&`, `<` and `>`.
///
/// ```
/// assert_eq!(ayas_render_ssr::escape_text("a < b & c"), "a &lt; b &amp; c");
/// ```
pub fn escape_text(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let _ = write_escaped_text(input, &mut out);
    out
}

/// Escapes an attribute value: `&`, `<`, `>`, `"` and `'`.
///
/// ```
/// assert_eq!(
///     ayas_render_ssr::escape_attribute("say \"hi\""),
///     "say &quot;hi&quot;"
/// );
/// ```
pub fn escape_attribute(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let _ = write_escaped_attribute(input, &mut out);
    out
}

/// Writes `text` to `out`, escaping `&`, `<` and `>`.
pub fn write_escaped_text(text: &str, out: &mut impl fmt::Write) -> fmt::Result {
    write_escaped(text, out, false)
}

/// Writes an attribute value to `out`, escaping `&`, `<`, `>`, `"` and `'`.
pub fn write_escaped_attribute(text: &str, out: &mut impl fmt::Write) -> fmt::Result {
    write_escaped(text, out, true)
}

fn write_escaped(text: &str, out: &mut impl fmt::Write, attribute: bool) -> fmt::Result {
    let bytes = text.as_bytes();
    let mut last = 0usize;
    for (index, byte) in bytes.iter().enumerate() {
        let replacement = match byte {
            b'&' => "&amp;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            b'"' if attribute => "&quot;",
            b'\'' if attribute => "&#x27;",
            _ => continue,
        };
        out.write_str(&text[last..index])?;
        out.write_str(replacement)?;
        last = index + 1;
    }
    out.write_str(&text[last..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_the_three_text_characters() {
        assert_eq!(
            escape_text("<script>alert(\"a & b\")</script>"),
            "&lt;script&gt;alert(\"a &amp; b\")&lt;/script&gt;"
        );
    }

    #[test]
    fn escapes_quotes_only_in_attributes() {
        assert_eq!(escape_text("it's \"fine\""), "it's \"fine\"");
        assert_eq!(
            escape_attribute("a\"b'c<d>e&f"),
            "a&quot;b&#x27;c&lt;d&gt;e&amp;f"
        );
    }

    #[test]
    fn keeps_unicode_and_plain_text_unchanged() {
        let text = "Olá, mundo! 日本語";
        assert_eq!(escape_text(text), text);
        assert_eq!(escape_attribute(text), text);
    }

    #[test]
    fn writes_into_a_string_buffer() {
        let mut out = String::new();
        let _ = write_escaped_attribute("x < y", &mut out);
        assert_eq!(out, "x &lt; y");
    }
}
