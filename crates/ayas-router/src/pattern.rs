//! URL segments and percent-encoding helpers.

/// One URL segment of a route pattern.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Segment {
    /// A literal segment (`blog`).
    Static(String),
    /// A single dynamic segment (`[slug]`).
    Dynamic(String),
    /// A catch-all segment (`[...path]`), matching one or more segments.
    CatchAll(String),
}

impl Segment {
    /// Precedence rank: static (0) before dynamic (1) before catch-all (2).
    pub fn rank(&self) -> u8 {
        match self {
            Self::Static(_) => 0,
            Self::Dynamic(_) => 1,
            Self::CatchAll(_) => 2,
        }
    }

    /// Route pattern text for this segment (`blog`, `[slug]`, `[...path]`).
    pub fn pattern(&self) -> String {
        match self {
            Self::Static(name) => name.clone(),
            Self::Dynamic(name) => format!("[{name}]"),
            Self::CatchAll(name) => format!("[...{name}]"),
        }
    }

    /// Shape signature used to detect conflicting routes.
    pub fn shape(&self) -> String {
        match self {
            Self::Static(name) => format!("s:{name}"),
            Self::Dynamic(_) => "d:".to_owned(),
            Self::CatchAll(_) => "c:".to_owned(),
        }
    }
}

/// Percent-encodes a value for use in one URL path segment.
///
/// Unreserved characters (`A-Z a-z 0-9 - _ . ~`) pass through; everything else
/// becomes `%XX` with uppercase hex digits.
pub fn percent_encode(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push_str(&format!("{byte:02X}"));
        }
    }
    out
}

/// Decodes `%XX` escapes in a path parameter (lossy UTF-8 for invalid bytes).
///
/// Invalid or incomplete escapes are kept as literal text.
pub fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%'
            && index + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex(bytes[index + 1]), hex(bytes[index + 2]))
        {
            out.push((high << 4) | low);
            index += 3;
            continue;
        }
        out.push(bytes[index]);
        index += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}
