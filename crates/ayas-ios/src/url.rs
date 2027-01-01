//! URL scheme validation for platform open-url requests.

/// Returns whether a URL uses an allowed `http`, `https`, or `mailto` scheme.
pub fn is_allowed_url(url: &str) -> bool {
    let Some((scheme, remainder)) = url.split_once(':') else {
        return false;
    };
    if remainder.is_empty()
        || scheme.is_empty()
        || !scheme.bytes().enumerate().all(|(i, b)| {
            if i == 0 {
                b.is_ascii_alphabetic()
            } else {
                b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.')
            }
        })
    {
        return false;
    }
    if scheme.eq_ignore_ascii_case("mailto") {
        return !remainder.trim().is_empty() && !remainder.chars().any(char::is_whitespace);
    }
    if scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https") {
        return remainder.starts_with("//")
            && remainder[2..]
                .split('/')
                .next()
                .is_some_and(|host| !host.is_empty() && !host.chars().any(char::is_whitespace));
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_supported_url_schemes() {
        for url in [
            "https://example.com",
            "HTTP://example.com/a",
            "mailto:a@example.com",
        ] {
            assert!(is_allowed_url(url), "{url}");
        }
        for url in [
            "javascript:alert(1)",
            "file:///tmp/x",
            "https:///path",
            "mailto: ",
            "https://bad host",
        ] {
            assert!(!is_allowed_url(url), "{url}");
        }
    }
}
