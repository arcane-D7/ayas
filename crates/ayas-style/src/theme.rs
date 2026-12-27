//! `@theme` token parsing.

use std::collections::BTreeMap;

use crate::error::StyleError;

/// Parsed `@theme` tokens (`--name: value`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Theme {
    tokens: BTreeMap<String, String>,
}

impl Theme {
    /// Creates an empty theme.
    pub fn new() -> Self {
        Self::default()
    }

    /// Parses every `@theme { ... }` block in `css`; other CSS is ignored.
    pub fn parse(css: &str) -> Result<Self, StyleError> {
        let mut theme = Self::new();
        let mut rest = css;
        while let Some(position) = rest.find("@theme") {
            let after = &rest[position + "@theme".len()..];
            let Some(open) = after.find('{') else {
                return Err(StyleError::MalformedTheme(
                    "`@theme` without an opening brace".to_owned(),
                ));
            };
            let block = take_block(&after[open..])?;
            theme.parse_declarations(block)?;
            rest = &after[open + block.len() + 1..];
        }
        Ok(theme)
    }

    /// Inserts or replaces a token, for example `--color-primary`.
    pub fn insert(&mut self, name: impl Into<String>, value: impl Into<String>) {
        self.tokens.insert(name.into(), value.into());
    }

    /// Looks up a token by its full name (`--color-primary`).
    pub fn token(&self, name: &str) -> Option<&str> {
        self.tokens.get(name).map(String::as_str)
    }

    /// Looks up a color token and returns its CSS value (`var(--color-primary)`).
    pub fn color(&self, name: &str) -> Option<String> {
        let key = format!("--color-{name}");
        self.tokens.get(&key).map(|_| format!("var({key})"))
    }

    /// Number of tokens.
    pub fn len(&self) -> usize {
        self.tokens.len()
    }

    /// True when the theme has no tokens.
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// All tokens in sorted order.
    pub fn tokens(&self) -> impl Iterator<Item = (&str, &str)> {
        self.tokens
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
    }

    /// Spacing base in rem (`--spacing`, default `0.25`).
    pub fn spacing_rem(&self) -> f64 {
        self.tokens
            .get("--spacing")
            .and_then(|value| value.strip_suffix("rem"))
            .and_then(|number| number.trim().parse::<f64>().ok())
            .filter(|value| *value > 0.0)
            .unwrap_or(0.25)
    }

    fn parse_declarations(&mut self, block: &str) -> Result<(), StyleError> {
        for raw in block.split(';') {
            let declaration = raw.trim();
            if declaration.is_empty() {
                continue;
            }
            let Some((name, value)) = declaration.split_once(':') else {
                return Err(StyleError::MalformedTheme(format!(
                    "declaration `{declaration}` has no `:`"
                )));
            };
            let name = name.trim();
            let value = value.trim();
            if !name.starts_with("--") || name.len() < 3 || name.contains(char::is_whitespace) {
                return Err(StyleError::MalformedTheme(format!(
                    "`{name}` is not a custom property"
                )));
            }
            if value.is_empty() {
                return Err(StyleError::MalformedTheme(format!(
                    "token `{name}` has no value"
                )));
            }
            self.tokens.insert(name.to_owned(), value.to_owned());
        }
        Ok(())
    }
}

/// Returns the content between the opening brace and its matching close brace.
fn take_block(input: &str) -> Result<&str, StyleError> {
    let mut depth = 0usize;
    for (index, character) in input.char_indices() {
        match character {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Ok(&input[1..index]);
                }
            }
            _ => {}
        }
    }
    Err(StyleError::MalformedTheme(
        "unclosed `@theme` block".to_owned(),
    ))
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn parses_theme_blocks_and_ignores_other_css() {
        let css = r#"
            @import "tailwindcss";
            @theme {
                --color-primary: oklch(0.62 0.19 250);
                --spacing: 0.5rem;
            }
            body { color: red; }
            @theme { --radius-card: 0.75rem; }
        "#;
        let theme = Theme::parse(css).expect("theme");
        assert_eq!(theme.token("--color-primary"), Some("oklch(0.62 0.19 250)"));
        assert_eq!(
            theme.color("primary").as_deref(),
            Some("var(--color-primary)")
        );
        assert_eq!(theme.token("--radius-card"), Some("0.75rem"));
        assert_eq!(theme.spacing_rem(), 0.5);
        assert_eq!(theme.len(), 3);
    }

    #[test]
    fn default_spacing_is_a_quarter_rem() {
        assert_eq!(Theme::new().spacing_rem(), 0.25);
    }

    #[test]
    fn rejects_a_declaration_without_colon() {
        let error = Theme::parse("@theme { --color-primary }").expect_err("malformed");
        assert_eq!(
            error,
            StyleError::MalformedTheme("declaration `--color-primary` has no `:`".to_owned())
        );
    }

    #[test]
    fn rejects_non_custom_properties() {
        let error = Theme::parse("@theme { color: red; }").expect_err("malformed");
        assert!(format!("{error}").contains("not a custom property"));
    }

    #[test]
    fn rejects_an_unclosed_block() {
        let error = Theme::parse("@theme { --color-primary: red;").expect_err("unclosed");
        assert!(format!("{error}").contains("unclosed"));
    }
}
