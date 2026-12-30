//! Compilation of utility classes to CSS.

use std::collections::BTreeSet;

use crate::error::StyleError;
use crate::theme::Theme;
use crate::utility::{Decls, parse_utility};

/// Result of compiling a class list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compiled {
    /// Generated CSS (theme variables followed by utility rules).
    pub css: String,
    /// Classes the engine does not understand, sorted.
    pub unknown: Vec<String>,
}

/// Compiles utility classes against a theme.
#[derive(Debug, Clone)]
pub struct StyleEngine {
    theme: Theme,
}

struct Rule {
    class: String,
    media: Option<String>,
    selector: String,
    declarations: Decls,
}

impl StyleEngine {
    /// Creates an engine for `theme`.
    pub fn new(theme: Theme) -> Self {
        Self { theme }
    }

    /// The theme used by this engine.
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Compiles classes to CSS, reporting unknown classes without failing.
    pub fn compile(&self, classes: &[String]) -> Compiled {
        let unique: BTreeSet<&str> = classes
            .iter()
            .map(String::as_str)
            .filter(|class| !class.is_empty())
            .collect();
        let mut rules = Vec::new();
        let mut unknown = Vec::new();
        for class in unique {
            match build_rule(class, &self.theme) {
                Some(rule) => rules.push(rule),
                None => unknown.push(class.to_owned()),
            }
        }
        rules.sort_by(|left, right| {
            (left.media.as_deref(), left.class.as_str())
                .cmp(&(right.media.as_deref(), right.class.as_str()))
        });
        Compiled {
            css: emit_css(&self.theme, &rules),
            unknown,
        }
    }

    /// Compiles classes into the documented native style subset.
    pub fn compile_native(&self, classes: &[String]) -> crate::native::NativeCompiled {
        let mut result = crate::native::NativeCompiled::default();
        let unique: BTreeSet<&str> = classes
            .iter()
            .map(String::as_str)
            .filter(|class| !class.is_empty())
            .collect();
        for class in unique {
            let (variants, base) = split_variants(class);
            if !variants.is_empty() {
                result.unsupported.push(crate::native::UnsupportedClass {
                    class: class.to_owned(),
                    reason: "variant".to_owned(),
                });
                continue;
            }
            let Some(declarations) = parse_utility(base, &self.theme) else {
                result.unknown.push(class.to_owned());
                continue;
            };
            let mut reason = None;
            for (property, value) in declarations {
                if let Err(why) =
                    crate::native::lower::apply(&mut result.style, &property, &value, &self.theme)
                {
                    reason = Some(why);
                    break;
                }
            }
            if let Some(reason) = reason {
                result.unsupported.push(crate::native::UnsupportedClass {
                    class: class.to_owned(),
                    reason,
                });
            }
        }
        result
    }

    /// Compiles classes and fails when any class is unknown.
    pub fn compile_strict(&self, classes: &[String]) -> Result<String, StyleError> {
        let compiled = self.compile(classes);
        if compiled.unknown.is_empty() {
            Ok(compiled.css)
        } else {
            Err(StyleError::UnknownClasses(compiled.unknown))
        }
    }
}

fn build_rule(class: &str, theme: &Theme) -> Option<Rule> {
    let (variants, base) = split_variants(class);
    if base.is_empty() {
        return None;
    }
    let declarations = parse_utility(base, theme)?;
    let mut pseudos = String::new();
    let mut media = Vec::new();
    for variant in variants {
        match variant {
            "hover" => pseudos.push_str(":hover"),
            "focus" => pseudos.push_str(":focus"),
            "focus-visible" => pseudos.push_str(":focus-visible"),
            "active" => pseudos.push_str(":active"),
            "disabled" => pseudos.push_str(":disabled"),
            "dark" => media.push("(prefers-color-scheme: dark)"),
            "sm" => media.push("(min-width: 40rem)"),
            "md" => media.push("(min-width: 48rem)"),
            "lg" => media.push("(min-width: 64rem)"),
            "xl" => media.push("(min-width: 80rem)"),
            "2xl" => media.push("(min-width: 96rem)"),
            _ => return None,
        }
    }
    let selector = format!(".{}{}", escape_class(class), pseudos);
    Some(Rule {
        class: class.to_owned(),
        media: (!media.is_empty()).then(|| media.join(" and ")),
        selector,
        declarations,
    })
}

/// Splits `md:hover:bg-primary` into variants and the base utility.
pub(crate) fn split_variants(class: &str) -> (Vec<&str>, &str) {
    let mut variants = Vec::new();
    let mut depth = 0i32;
    let mut start = 0usize;
    for (index, character) in class.char_indices() {
        match character {
            '[' => depth += 1,
            ']' => depth -= 1,
            ':' if depth == 0 => {
                variants.push(&class[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    (variants, &class[start..])
}

fn escape_class(class: &str) -> String {
    let mut out = String::with_capacity(class.len());
    for character in class.chars() {
        if character.is_ascii_alphanumeric() || matches!(character, '-' | '_') {
            out.push(character);
        } else {
            out.push('\\');
            out.push(character);
        }
    }
    out
}

fn emit_css(theme: &Theme, rules: &[Rule]) -> String {
    let mut out = String::new();
    if !theme.is_empty() {
        out.push_str(":root {\n");
        for (name, value) in theme.tokens() {
            out.push_str(&format!("  {name}: {value};\n"));
        }
        out.push_str("}\n");
    }
    let mut index = 0usize;
    while index < rules.len() {
        let media = rules[index].media.clone();
        if let Some(media) = media {
            out.push_str(&format!("@media {media} {{\n"));
            while index < rules.len() && rules[index].media.as_deref() == Some(media.as_str()) {
                write_rule(&rules[index], "  ", &mut out);
                index += 1;
            }
            out.push_str("}\n");
        } else {
            write_rule(&rules[index], "", &mut out);
            index += 1;
        }
    }
    out
}

fn write_rule(rule: &Rule, indent: &str, out: &mut String) {
    out.push_str(&format!("{indent}{} {{\n", rule.selector));
    for (property, value) in &rule.declarations {
        out.push_str(&format!("{indent}  {property}: {value};\n"));
    }
    out.push_str(&format!("{indent}}}\n"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lowers_absolute_position_and_inset_utilities_without_warnings() {
        let engine = StyleEngine::new(Theme::default());
        let classes = ["absolute", "left-0", "right-[12px]", "bottom-[25%]"]
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let result = engine.compile_native(&classes);
        assert!(result.unknown.is_empty());
        assert!(result.unsupported.is_empty());
        assert_eq!(result.style.position, Some(crate::Position::Absolute));
        assert_eq!(result.style.inset[0], None);
        assert_eq!(result.style.inset[1], Some(crate::Length::Px(12.0)));
        assert_eq!(result.style.inset[2], Some(crate::Length::Percent(25.0)));
        assert_eq!(result.style.inset[3], Some(crate::Length::Px(0.0)));
    }

    #[test]
    fn lowers_inset_zero_and_full_positions() {
        let engine = StyleEngine::new(Theme::default());
        let fill = engine.compile_native(&["inset-0".into()]);
        assert_eq!(fill.style.inset, [Some(crate::Length::Px(0.0)); 4]);
        let full = engine.compile_native(&["relative".into(), "top-full".into()]);
        assert_eq!(full.style.position, Some(crate::Position::Relative));
        assert_eq!(full.style.inset[0], Some(crate::Length::Percent(100.0)));
    }

    #[test]
    fn splits_variants_outside_brackets() {
        assert_eq!(
            split_variants("md:hover:bg-primary"),
            (vec!["md", "hover"], "bg-primary")
        );
        assert_eq!(
            split_variants("bg-[url(a:b)]"),
            (Vec::new(), "bg-[url(a:b)]")
        );
        assert_eq!(split_variants("p-4"), (Vec::new(), "p-4"));
    }

    #[test]
    fn escapes_special_characters_in_selectors() {
        assert_eq!(
            escape_class("md:hover:bg-[#ff0000]"),
            "md\\:hover\\:bg-\\[\\#ff0000\\]"
        );
        assert_eq!(escape_class("p-4"), "p-4");
    }
}
