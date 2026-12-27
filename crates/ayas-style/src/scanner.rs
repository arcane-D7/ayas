//! Class token scanner: finds literal `class="..."` attributes in source files.

use std::collections::BTreeSet;

/// Scans `source` for literal `class="..."` / `class='...'` attributes and returns
/// the sorted, deduplicated class tokens.
///
/// Line comments (`//`), block comments (`/* */`) and strings outside an element tag
/// are skipped. Dynamic attributes (`class={...}`) are not scanned.
pub fn scan_source(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut classes = BTreeSet::new();
    let mut index = 0usize;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'/' && next(bytes, index) == Some(b'/') {
            index = skip_line(bytes, index);
        } else if byte == b'/' && next(bytes, index) == Some(b'*') {
            index = skip_block_comment(bytes, index);
        } else if byte == b'"' || byte == b'\'' {
            index = skip_string(bytes, index);
        } else if byte == b'<' && is_tag_start(bytes, index) {
            index = scan_tag(bytes, index, &mut classes);
        } else {
            index += 1;
        }
    }
    classes.into_iter().collect()
}

fn is_tag_start(bytes: &[u8], index: usize) -> bool {
    let Some(&next) = bytes.get(index + 1) else {
        return false;
    };
    if next == b'>' {
        return true;
    }
    if next.is_ascii_lowercase() {
        return true;
    }
    if next == b'/' {
        return matches!(bytes.get(index + 2), Some(b'>') | Some(b'a'..=b'z'));
    }
    false
}

fn scan_tag(bytes: &[u8], start: usize, classes: &mut BTreeSet<String>) -> usize {
    let mut index = start + 1;
    if bytes.get(index) == Some(&b'/') {
        index += 1;
    }
    if bytes.get(index) == Some(&b'>') {
        return index + 1;
    }
    while index < bytes.len() {
        match bytes[index] {
            b'>' => return index + 1,
            b'"' | b'\'' => index = skip_string(bytes, index),
            b'{' => index = skip_braces(bytes, index),
            byte if is_ident(byte) => {
                let ident_start = index;
                while index < bytes.len() && (is_ident(bytes[index]) || bytes[index] == b'-') {
                    index += 1;
                }
                if &bytes[ident_start..index] == b"class"
                    && let Some(next_index) = read_class_attribute(bytes, index, classes)
                {
                    index = next_index;
                }
            }
            _ => index += 1,
        }
    }
    index
}

fn read_class_attribute(
    bytes: &[u8],
    mut index: usize,
    classes: &mut BTreeSet<String>,
) -> Option<usize> {
    index = skip_whitespace(bytes, index);
    if bytes.get(index) != Some(&b'=') {
        return None;
    }
    index = skip_whitespace(bytes, index + 1);
    let quote = *bytes.get(index)?;
    if quote != b'"' && quote != b'\'' {
        return None;
    }
    index += 1;
    let mut value = Vec::new();
    while index < bytes.len() {
        match bytes[index] {
            byte if byte == quote => {
                for token in String::from_utf8_lossy(&value).split_whitespace() {
                    classes.insert(token.to_owned());
                }
                return Some(index + 1);
            }
            b'\\' => {
                index += 1;
                if let Some(&escaped) = bytes.get(index) {
                    value.push(escaped);
                    index += 1;
                }
            }
            byte => {
                value.push(byte);
                index += 1;
            }
        }
    }
    None
}

fn next(bytes: &[u8], index: usize) -> Option<u8> {
    bytes.get(index + 1).copied()
}

fn is_ident(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn skip_whitespace(bytes: &[u8], mut index: usize) -> usize {
    while index < bytes.len() && bytes[index].is_ascii_whitespace() {
        index += 1;
    }
    index
}

fn skip_line(bytes: &[u8], mut index: usize) -> usize {
    while index < bytes.len() && bytes[index] != b'\n' {
        index += 1;
    }
    index
}

fn skip_block_comment(bytes: &[u8], mut index: usize) -> usize {
    index += 2;
    while index + 1 < bytes.len() {
        if bytes[index] == b'*' && bytes[index + 1] == b'/' {
            return index + 2;
        }
        index += 1;
    }
    bytes.len()
}

fn skip_string(bytes: &[u8], mut index: usize) -> usize {
    let quote = bytes[index];
    index += 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            byte if byte == quote => return index + 1,
            _ => index += 1,
        }
    }
    bytes.len()
}

fn skip_braces(bytes: &[u8], start: usize) -> usize {
    let mut depth = 0usize;
    let mut index = start;
    while index < bytes.len() {
        match bytes[index] {
            b'{' => {
                depth += 1;
                index += 1;
            }
            b'}' => {
                depth -= 1;
                index += 1;
                if depth == 0 {
                    return index;
                }
            }
            b'"' | b'\'' => index = skip_string(bytes, index),
            b'/' if next(bytes, index) == Some(b'/') => index = skip_line(bytes, index),
            _ => index += 1,
        }
    }
    bytes.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_literal_class_attributes() {
        let source = r#"
            fn page() {
                rsx! {
                    <div class="mx-auto p-4">
                        <p class='text-sm'>"Hello"</p>
                    </div>
                }
            }
        "#;
        assert_eq!(scan_source(source), vec!["mx-auto", "p-4", "text-sm"]);
    }

    #[test]
    fn ignores_comments_and_other_strings() {
        let source = r#"
            // class="ignored-line"
            /* class="ignored-block" */
            let text = "class=\"ignored-string\"";
            let class = "still-not-an-attribute";
            <div data-class="nope" class="kept"></div>
        "#;
        assert_eq!(scan_source(source), vec!["kept"]);
    }

    #[test]
    fn deduplicates_tokens_and_keeps_variants() {
        let source = r#"<div class="p-4 hover:bg-primary p-4 md:flex"></div>"#;
        assert_eq!(
            scan_source(source),
            vec!["hover:bg-primary", "md:flex", "p-4"]
        );
    }

    #[test]
    fn skips_dynamic_class_expressions() {
        let source = r#"<div class={move || format!("p-{}", n)}></div>"#;
        assert!(scan_source(source).is_empty());
    }
}
