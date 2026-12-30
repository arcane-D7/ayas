//! Tailwind-v4-style theme and utility engine for Ayas.
//!
//! ```
//! use ayas_style::{StyleEngine, Theme};
//!
//! let theme = Theme::parse("@theme { --color-primary: oklch(0.62 0.19 250); }").expect("theme");
//! let engine = StyleEngine::new(theme);
//! let compiled = engine.compile(&["p-4".to_owned(), "bg-primary".to_owned()]);
//! assert!(compiled.css.contains("--color-primary"));
//! assert!(compiled.css.contains("padding: 1rem;"));
//! assert!(compiled.unknown.is_empty());
//! ```

#![forbid(unsafe_code)]

mod engine;
mod error;
mod native;
mod scanner;
mod theme;
mod utility;

pub use engine::{Compiled, StyleEngine};
pub use error::StyleError;
pub use native::{
    AlignItems, Color, Corners, Display, Edges, FlexDirection, FlexWrap, JustifyContent, Length,
    NativeCompiled, Overflow, Position, Style, TextAlign, TextTransform, UnsupportedClass,
    parse_color, parse_length,
};
pub use scanner::scan_source;
pub use theme::Theme;
