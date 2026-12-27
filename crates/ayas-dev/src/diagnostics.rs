//! Structured compiler diagnostics emitted by Cargo and rustc.

use serde::{Deserialize, Serialize};

/// One compiler error or warning with its primary source location.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Diagnostic {
    /// Severity, normally `error` or `warning`.
    pub level: String,
    /// Compiler diagnostic code, when present.
    pub code: Option<String>,
    /// Human-readable diagnostic message.
    pub message: String,
    /// Source file from the first span, when present.
    pub file: Option<String>,
    /// One-based source line from the first span, when present.
    pub line: Option<u32>,
    /// One-based source column from the first span, when present.
    pub column: Option<u32>,
    /// Source excerpt or span label, when present.
    pub snippet: Option<String>,
    /// Rendered compiler output with ANSI CSI sequences removed.
    pub rendered: String,
}

/// Removes ANSI CSI escape sequences from text.
pub fn strip_ansi(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for seq in chars.by_ref() {
                if ('@'..='~').contains(&seq) {
                    break;
                }
            }
        } else {
            output.push(ch);
        }
    }
    output
}

/// Parses Cargo JSON compiler messages, ignoring unrelated output.
pub fn parse_cargo_json(lines: impl Iterator<Item = String>) -> Vec<Diagnostic> {
    lines.filter_map(|line| parse_line(&line)).collect()
}

fn parse_line(line: &str) -> Option<Diagnostic> {
    let value: serde_json::Value = serde_json::from_str(line).ok()?;
    if value["reason"].as_str()? != "compiler-message" {
        return None;
    }
    let message = &value["message"];
    let level = message["level"].as_str()?;
    if level != "error" && level != "warning" {
        return None;
    }
    let span = message["spans"].as_array().and_then(|spans| spans.first());
    let snippet = span.and_then(span_snippet);
    Some(Diagnostic {
        level: level.to_owned(),
        code: message["code"]["code"].as_str().map(str::to_owned),
        message: message["message"].as_str().unwrap_or_default().to_owned(),
        file: span
            .and_then(|item| item["file_name"].as_str())
            .map(str::to_owned),
        line: span
            .and_then(|item| item["line_start"].as_u64())
            .and_then(|n| u32::try_from(n).ok()),
        column: span
            .and_then(|item| item["column_start"].as_u64())
            .and_then(|n| u32::try_from(n).ok()),
        snippet,
        rendered: strip_ansi(message["rendered"].as_str().unwrap_or("")),
    })
}

fn span_snippet(span: &serde_json::Value) -> Option<String> {
    let text = span["text"]
        .as_array()
        .map(|lines| {
            lines
                .iter()
                .filter_map(|line| line["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n")
        })
        .filter(|text| !text.is_empty());
    text.or_else(|| span["label"].as_str().map(str::to_owned))
}

/// A failed Cargo build and the diagnostics that explain it.
#[derive(Clone, Debug)]
pub struct BuildFailure {
    /// Compiler diagnostics captured from Cargo JSON output.
    pub diagnostics: Vec<Diagnostic>,
    /// A concise textual summary of errors.
    pub summary: String,
}

impl BuildFailure {
    /// Iterates over error diagnostics only.
    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter().filter(|item| item.level == "error")
    }

    /// Formats up to `limit` errors as readable source locations.
    pub fn format_summary(&self, limit: usize) -> String {
        let lines = self.errors().take(limit).map(|item| {
            let code = item
                .code
                .as_ref()
                .map(|code| format!("[{code}]"))
                .unwrap_or_default();
            let location = item
                .file
                .as_ref()
                .map(|file| {
                    let line = item
                        .line
                        .map(|n| n.to_string())
                        .unwrap_or_else(|| "?".into());
                    let column = item
                        .column
                        .map(|n| n.to_string())
                        .unwrap_or_else(|| "?".into());
                    format!(" ({file}:{line}:{column})")
                })
                .unwrap_or_default();
            format!("error{code}: {}{}", item.message, location)
        });
        lines.collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::{parse_cargo_json, strip_ansi};

    #[test]
    fn parses_compiler_errors_and_warnings_only() {
        let error = r#"{"reason":"compiler-message","message":{"level":"error","code":{"code":"E0308"},"message":"mismatched types","spans":[{"file_name":"app/page.rs","line_start":4,"column_start":9,"text":[{"text":"let n: u32 = \"x\";"},{"text":"next line"}]}],"rendered":"\\u001b[31merror\\u001b[0m"}}"#;
        let warning = r#"{"reason":"compiler-message","message":{"level":"warning","message":"unused","spans":[]}}"#;
        let lines = vec![
            error.to_owned(),
            warning.to_owned(),
            "noise".to_owned(),
            r#"{"reason":"build-finished"}"#.to_owned(),
        ];
        let diagnostics = parse_cargo_json(lines.into_iter());
        assert_eq!(diagnostics.len(), 2);
        assert_eq!(diagnostics[0].code.as_deref(), Some("E0308"));
        assert_eq!(diagnostics[0].file.as_deref(), Some("app/page.rs"));
        assert_eq!(diagnostics[0].line, Some(4));
        assert_eq!(diagnostics[0].column, Some(9));
        assert_eq!(
            diagnostics[0].snippet.as_deref(),
            Some(
                r#"let n: u32 = "x";
next line"#
            )
        );
        assert_eq!(diagnostics[1].level, "warning");
    }

    #[test]
    fn strips_csi_ansi_sequences() {
        assert_eq!(strip_ansi("\u{1b}[31mred\u{1b}[0m"), "red");
    }
}
