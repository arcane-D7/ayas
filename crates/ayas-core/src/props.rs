//! Literal props for islands: flat JSON encoding and decoding (no serde).

/// A value that can be encoded as a JSON scalar island prop.
pub trait PropValue {
    /// JSON encoding of the value.
    fn to_json(&self) -> String;
}

impl<T: PropValue + ?Sized> PropValue for &T {
    fn to_json(&self) -> String {
        (**self).to_json()
    }
}

impl PropValue for str {
    fn to_json(&self) -> String {
        quote_json(self)
    }
}

impl PropValue for String {
    fn to_json(&self) -> String {
        quote_json(self)
    }
}

impl PropValue for bool {
    fn to_json(&self) -> String {
        self.to_string()
    }
}

macro_rules! int_prop {
    ($($ty:ty),* $(,)?) => {
        $(impl PropValue for $ty {
            fn to_json(&self) -> String {
                self.to_string()
            }
        })*
    };
}

int_prop!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl PropValue for f32 {
    fn to_json(&self) -> String {
        float_json(f64::from(*self))
    }
}

impl PropValue for f64 {
    fn to_json(&self) -> String {
        float_json(*self)
    }
}

fn float_json(value: f64) -> String {
    if value.is_finite() {
        value.to_string()
    } else {
        "null".to_owned()
    }
}

/// A flat JSON object of island props (keys in insertion order).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Props {
    entries: Vec<(String, String)>,
}

impl Props {
    /// Creates an empty prop set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a prop; the value is JSON-encoded with [`PropValue`].
    pub fn with(mut self, name: &str, value: impl PropValue) -> Self {
        self.entries.push((name.to_owned(), value.to_json()));
        self
    }

    /// Serializes the props as a flat JSON object.
    pub fn to_json(&self) -> String {
        let mut out = String::from("{");
        for (index, (name, value)) in self.entries.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&quote_json(name));
            out.push(':');
            out.push_str(value);
        }
        out.push('}');
        out
    }

    /// True when no prop is set.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Raw JSON value of one prop.
    pub fn get_raw(&self, name: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

/// A type that can be decoded from a raw JSON scalar prop token.
pub trait PropDecode: Sized {
    /// Decodes a raw JSON value token, returning `None` when it does not match.
    fn decode_prop(raw: &str) -> Option<Self>;
}

impl PropDecode for String {
    fn decode_prop(raw: &str) -> Option<Self> {
        if raw.len() >= 2 && raw.starts_with('"') && raw.ends_with('"') {
            Some(unescape_json(&raw[1..raw.len() - 1]))
        } else {
            None
        }
    }
}

impl PropDecode for bool {
    fn decode_prop(raw: &str) -> Option<Self> {
        match raw {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        }
    }
}

macro_rules! int_decode {
    ($($ty:ty),* $(,)?) => {
        $(impl PropDecode for $ty {
            fn decode_prop(raw: &str) -> Option<Self> {
                raw.parse().ok()
            }
        })*
    };
}

int_decode!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize);

impl PropDecode for f32 {
    fn decode_prop(raw: &str) -> Option<Self> {
        raw.parse().ok()
    }
}

impl PropDecode for f64 {
    fn decode_prop(raw: &str) -> Option<Self> {
        raw.parse().ok()
    }
}

/// Parses the flat JSON object emitted by [`Props::to_json`] into raw values.
pub fn parse_props(json: &str) -> Vec<(String, String)> {
    let bytes = json.as_bytes();
    let mut entries = Vec::new();
    let mut index = 0usize;
    skip_ws(bytes, &mut index);
    if bytes.get(index) != Some(&b'{') {
        return entries;
    }
    index += 1;
    loop {
        skip_ws(bytes, &mut index);
        match bytes.get(index) {
            Some(b'}') | None => break,
            Some(b',') => {
                index += 1;
                continue;
            }
            Some(b'"') => {}
            _ => break,
        }
        let Some((key, next)) = read_json_string(json, index) else {
            break;
        };
        index = next;
        skip_ws(bytes, &mut index);
        if bytes.get(index) != Some(&b':') {
            break;
        }
        index += 1;
        skip_ws(bytes, &mut index);
        let start = index;
        if bytes.get(index) == Some(&b'"') {
            let Some((_, next)) = read_json_string(json, index) else {
                break;
            };
            index = next;
        } else {
            while index < bytes.len() && !matches!(bytes[index], b',' | b'}' | b' ' | b'\n') {
                index += 1;
            }
        }
        if start < index {
            entries.push((key, json[start..index].to_owned()));
        }
    }
    entries
}

/// Decodes one typed prop by name; `None` when missing or malformed.
pub fn decode_prop<T: PropDecode>(entries: &[(String, String)], name: &str) -> Option<T> {
    entries
        .iter()
        .find(|(key, _)| key == name)
        .and_then(|(_, raw)| T::decode_prop(raw))
}

fn skip_ws(bytes: &[u8], index: &mut usize) {
    while matches!(bytes.get(*index), Some(b' ' | b'\n' | b'\r' | b'\t')) {
        *index += 1;
    }
}

fn read_json_string(json: &str, start: usize) -> Option<(String, usize)> {
    let bytes = json.as_bytes();
    if bytes.get(start) != Some(&b'"') {
        return None;
    }
    let mut index = start + 1;
    let mut out = String::new();
    while index < bytes.len() {
        match bytes[index] {
            b'"' => return Some((out, index + 1)),
            b'\\' => {
                index += 1;
                let escaped = *bytes.get(index)?;
                match escaped {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'b' => out.push('\u{0008}'),
                    b'f' => out.push('\u{000c}'),
                    b'u' => {
                        let hex = json.get(index + 1..index + 5)?;
                        let code = u32::from_str_radix(hex, 16).ok()?;
                        out.push(char::from_u32(code)?);
                        index += 4;
                    }
                    other => out.push(other as char),
                }
                index += 1;
            }
            byte => {
                out.push(byte as char);
                index += 1;
            }
        }
    }
    None
}

fn unescape_json(raw: &str) -> String {
    read_json_string(&format!("\"{raw}\""), 0)
        .map(|(value, _)| value)
        .unwrap_or_else(|| raw.to_owned())
}

fn quote_json(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other if (other as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", other as u32));
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn encodes_scalars_with_escaping() {
        let props = Props::new()
            .with("start", 3u32)
            .with("label", "a \"quote\"\n")
            .with("on", true)
            .with("ratio", 1.5f64);
        assert_eq!(
            props.to_json(),
            "{\"start\":3,\"label\":\"a \\\"quote\\\"\\n\",\"on\":true,\"ratio\":1.5}"
        );
        assert_eq!(props.get_raw("start"), Some("3"));
        assert!(!props.is_empty());
    }

    #[test]
    fn parses_and_decodes_flat_props() {
        let json = Props::new()
            .with("start", 7u32)
            .with("name", "hello, world")
            .with("flag", false)
            .to_json();
        let entries = parse_props(&json);
        assert_eq!(entries.len(), 3);
        assert_eq!(decode_prop::<u32>(&entries, "start"), Some(7));
        assert_eq!(
            decode_prop::<String>(&entries, "name").as_deref(),
            Some("hello, world")
        );
        assert_eq!(decode_prop::<bool>(&entries, "flag"), Some(false));
        assert_eq!(decode_prop::<u32>(&entries, "missing"), None);
    }

    #[test]
    fn empty_and_invalid_json_is_safe() {
        assert!(parse_props("{}").is_empty());
        assert!(parse_props("not json").is_empty());
        assert!(Props::new().is_empty());
        assert_eq!(decode_prop::<i64>(&[], "x"), None);
    }
}
