//! Errors returned by the style engine.

use std::fmt;

/// Failure from theme parsing or strict compilation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum StyleError {
    /// The `@theme` block could not be parsed.
    MalformedTheme(String),
    /// Strict compilation found classes the engine does not understand.
    UnknownClasses(Vec<String>),
}

impl fmt::Display for StyleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedTheme(message) => write!(f, "malformed @theme: {message}"),
            Self::UnknownClasses(classes) => {
                write!(f, "unknown utility classes: {}", classes.join(", "))
            }
        }
    }
}

impl std::error::Error for StyleError {}
