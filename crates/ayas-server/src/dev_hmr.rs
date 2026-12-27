//! Development-time HTML injection for the HMR browser client.

/// Adds the HMR script to HTML unless it is already present.
pub fn inject_hmr_script(html: &str, url: &str) -> String {
    if html.contains("/__ayas/hmr.js") {
        return html.to_owned();
    }
    let tag = format!("<script src=\"{url}/__ayas/hmr.js\"></script>");
    let lower = html.to_ascii_lowercase();
    if let Some(index) = lower.rfind("</body>") {
        let mut output = String::with_capacity(html.len() + tag.len());
        output.push_str(&html[..index]);
        output.push_str(&tag);
        output.push_str(&html[index..]);
        output
    } else {
        format!("{html}{tag}")
    }
}

#[cfg(test)]
mod tests {
    use super::inject_hmr_script;

    #[test]
    fn inserts_before_last_case_insensitive_body_end() {
        let html = "<body><main></main></BODY>";
        let result = inject_hmr_script(html, "http://localhost:9");
        assert!(
            result.contains(
                "</main><script src=\"http://localhost:9/__ayas/hmr.js\"></script></BODY>"
            )
        );
    }

    #[test]
    fn appends_when_body_end_is_missing() {
        assert_eq!(
            inject_hmr_script("<p>hi</p>", "x"),
            "<p>hi</p><script src=\"x/__ayas/hmr.js\"></script>"
        );
    }

    #[test]
    fn does_not_duplicate_existing_client() {
        let html = "<script src=\"x/__ayas/hmr.js\"></script>";
        assert_eq!(inject_hmr_script(html, "x"), html);
    }
}
