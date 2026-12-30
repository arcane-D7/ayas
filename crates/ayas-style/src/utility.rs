//! Utility grammar v0: maps one base class name to CSS declarations.

use crate::theme::Theme;

pub(crate) type Decls = Vec<(String, String)>;

type RuleFn = fn(&str, &Theme) -> Option<Decls>;

const RULES: &[RuleFn] = &[
    simple,
    positioned,
    overflow,
    text_size,
    font_weight,
    font_family,
    line_height,
    lengths,
    colors,
    radius,
    shadow,
    grid,
];

pub(crate) fn parse_utility(base: &str, theme: &Theme) -> Option<Decls> {
    for rule in RULES {
        if let Some(declarations) = rule(base, theme) {
            return Some(declarations);
        }
    }
    None
}

fn one(property: &str, value: impl Into<String>) -> Option<Decls> {
    Some(vec![(property.to_owned(), value.into())])
}

fn lookup<'a>(table: &'a [(&'static str, &'static str)], key: &str) -> Option<&'a str> {
    table
        .iter()
        .find(|(name, _)| *name == key)
        .map(|(_, value)| *value)
}

fn arbitrary(raw: &str) -> Option<String> {
    raw.strip_prefix('[')
        .and_then(|rest| rest.strip_suffix(']'))
        .map(|inner| inner.replace('_', " "))
}

fn simple(base: &str, _theme: &Theme) -> Option<Decls> {
    let (property, value) = match base {
        "block" => ("display", "block"),
        "inline-block" => ("display", "inline-block"),
        "inline" => ("display", "inline"),
        "flex" => ("display", "flex"),
        "inline-flex" => ("display", "inline-flex"),
        "grid" => ("display", "grid"),
        "hidden" => ("display", "none"),
        "contents" => ("display", "contents"),
        "table" => ("display", "table"),
        "static" => ("position", "static"),
        "relative" => ("position", "relative"),
        "absolute" => ("position", "absolute"),
        "fixed" => ("position", "fixed"),
        "sticky" => ("position", "sticky"),
        "flex-row" => ("flex-direction", "row"),
        "flex-col" => ("flex-direction", "column"),
        "flex-row-reverse" => ("flex-direction", "row-reverse"),
        "flex-col-reverse" => ("flex-direction", "column-reverse"),
        "flex-wrap" => ("flex-wrap", "wrap"),
        "flex-nowrap" => ("flex-wrap", "nowrap"),
        "items-start" => ("align-items", "flex-start"),
        "items-center" => ("align-items", "center"),
        "items-end" => ("align-items", "flex-end"),
        "items-baseline" => ("align-items", "baseline"),
        "items-stretch" => ("align-items", "stretch"),
        "justify-start" => ("justify-content", "flex-start"),
        "justify-center" => ("justify-content", "center"),
        "justify-end" => ("justify-content", "flex-end"),
        "justify-between" => ("justify-content", "space-between"),
        "justify-around" => ("justify-content", "space-around"),
        "justify-evenly" => ("justify-content", "space-evenly"),
        "text-left" => ("text-align", "left"),
        "text-center" => ("text-align", "center"),
        "text-right" => ("text-align", "right"),
        "text-justify" => ("text-align", "justify"),
        "text-start" => ("text-align", "start"),
        "text-end" => ("text-align", "end"),
        "uppercase" => ("text-transform", "uppercase"),
        "lowercase" => ("text-transform", "lowercase"),
        "capitalize" => ("text-transform", "capitalize"),
        "normal-case" => ("text-transform", "none"),
        "underline" => ("text-decoration-line", "underline"),
        "overline" => ("text-decoration-line", "overline"),
        "line-through" => ("text-decoration-line", "line-through"),
        "no-underline" => ("text-decoration-line", "none"),
        "grow" => ("flex-grow", "1"),
        "grow-0" => ("flex-grow", "0"),
        "shrink" => ("flex-shrink", "1"),
        "shrink-0" => ("flex-shrink", "0"),
        "rounded" => ("border-radius", "0.25rem"),
        "border" => ("border-width", "1px"),
        "shadow" => (
            "box-shadow",
            "0 1px 3px 0 rgb(0 0 0 / 0.1), 0 1px 2px -1px rgb(0 0 0 / 0.1)",
        ),
        _ => return None,
    };
    one(property, value)
}

const FONT_SIZES: &[(&str, &str, &str)] = &[
    ("xs", "0.75rem", "1rem"),
    ("sm", "0.875rem", "1.25rem"),
    ("base", "1rem", "1.5rem"),
    ("lg", "1.125rem", "1.75rem"),
    ("xl", "1.25rem", "1.75rem"),
    ("2xl", "1.5rem", "2rem"),
    ("3xl", "1.875rem", "2.25rem"),
    ("4xl", "2.25rem", "2.5rem"),
    ("5xl", "3rem", "1"),
];

fn positioned(base: &str, _theme: &Theme) -> Option<Decls> {
    if base == "inset-0" {
        return Some(
            ["top", "right", "bottom", "left"]
                .into_iter()
                .map(|side| (side.to_owned(), "0px".to_owned()))
                .collect(),
        );
    }
    for (prefix, property) in [
        ("top-", "top"),
        ("right-", "right"),
        ("bottom-", "bottom"),
        ("left-", "left"),
    ] {
        if let Some(raw) = base.strip_prefix(prefix) {
            let value = match raw {
                "0" => "0px".to_owned(),
                "full" => "100%".to_owned(),
                _ => arbitrary(raw)?,
            };
            return one(property, value);
        }
    }
    None
}

fn overflow(base: &str, _theme: &Theme) -> Option<Decls> {
    let value = match base {
        "overflow-hidden" => "hidden",
        "overflow-visible" => "visible",
        "overflow-y-auto" | "overflow-y-scroll" => return one("overflow-y", "scroll"),
        "flex-1" => {
            return Some(vec![
                ("flex-grow".into(), "1".into()),
                ("flex-basis".into(), "0px".into()),
            ]);
        }
        _ => return None,
    };
    one("overflow-y", value)
}

fn text_size(base: &str, _theme: &Theme) -> Option<Decls> {
    let raw = base.strip_prefix("text-")?;
    let (_, size, line_height) = FONT_SIZES.iter().find(|(name, _, _)| *name == raw)?;
    Some(vec![
        ("font-size".to_owned(), (*size).to_owned()),
        ("line-height".to_owned(), (*line_height).to_owned()),
    ])
}

const WEIGHTS: &[(&str, &str)] = &[
    ("thin", "100"),
    ("extralight", "200"),
    ("light", "300"),
    ("normal", "400"),
    ("medium", "500"),
    ("semibold", "600"),
    ("bold", "700"),
    ("extrabold", "800"),
    ("black", "900"),
];

fn font_weight(base: &str, _theme: &Theme) -> Option<Decls> {
    let raw = base.strip_prefix("font-")?;
    lookup(WEIGHTS, raw).and_then(|weight| one("font-weight", weight))
}

const FONT_FAMILIES: &[(&str, &str)] = &[
    ("sans", "ui-sans-serif, system-ui, sans-serif"),
    ("serif", "ui-serif, Georgia, serif"),
    ("mono", "ui-monospace, SFMono-Regular, monospace"),
];

fn font_family(base: &str, _theme: &Theme) -> Option<Decls> {
    let raw = base.strip_prefix("font-")?;
    lookup(FONT_FAMILIES, raw).and_then(|family| one("font-family", family))
}

const LINE_HEIGHTS: &[(&str, &str)] = &[
    ("none", "1"),
    ("tight", "1.25"),
    ("snug", "1.375"),
    ("normal", "1.5"),
    ("relaxed", "1.625"),
    ("loose", "2"),
];

fn line_height(base: &str, _theme: &Theme) -> Option<Decls> {
    let raw = base.strip_prefix("leading-")?;
    lookup(LINE_HEIGHTS, raw).and_then(|value| one("line-height", value))
}

const LENGTH_PREFIXES: &[(&str, &[&str])] = &[
    ("px-", &["padding-inline"]),
    ("py-", &["padding-block"]),
    ("pt-", &["padding-top"]),
    ("pr-", &["padding-right"]),
    ("pb-", &["padding-bottom"]),
    ("pl-", &["padding-left"]),
    ("p-", &["padding"]),
    ("mx-", &["margin-inline"]),
    ("my-", &["margin-block"]),
    ("mt-", &["margin-top"]),
    ("mr-", &["margin-right"]),
    ("mb-", &["margin-bottom"]),
    ("ml-", &["margin-left"]),
    ("m-", &["margin"]),
    ("gap-x-", &["column-gap"]),
    ("gap-y-", &["row-gap"]),
    ("gap-", &["gap"]),
    ("size-", &["width", "height"]),
    ("max-w-", &["max-width"]),
    ("min-w-", &["min-width"]),
    ("max-h-", &["max-height"]),
    ("min-h-", &["min-height"]),
    ("w-", &["width"]),
    ("h-", &["height"]),
];

const MAX_WIDTHS: &[(&str, &str)] = &[
    ("xs", "20rem"),
    ("sm", "24rem"),
    ("md", "28rem"),
    ("lg", "32rem"),
    ("xl", "36rem"),
    ("2xl", "42rem"),
    ("3xl", "48rem"),
    ("4xl", "56rem"),
    ("5xl", "64rem"),
    ("6xl", "72rem"),
    ("7xl", "80rem"),
    ("full", "100%"),
    ("none", "none"),
    ("prose", "65ch"),
];

fn lengths(base: &str, theme: &Theme) -> Option<Decls> {
    if let Some(raw) = base.strip_prefix("max-w-") {
        let value = match arbitrary(raw) {
            Some(inner) => inner,
            None => lookup(MAX_WIDTHS, raw)?.to_owned(),
        };
        return one("max-width", value);
    }
    for &(prefix, properties) in LENGTH_PREFIXES {
        let Some(raw) = base.strip_prefix(prefix) else {
            continue;
        };
        let value = length_value(raw, properties, theme)?;
        return Some(
            properties
                .iter()
                .map(|property| ((*property).to_owned(), value.clone()))
                .collect(),
        );
    }
    None
}

fn length_value(raw: &str, properties: &[&str], theme: &Theme) -> Option<String> {
    if let Some(inner) = arbitrary(raw) {
        return Some(inner);
    }
    match raw {
        "auto" => return Some("auto".to_owned()),
        "full" => return Some("100%".to_owned()),
        "px" => return Some("1px".to_owned()),
        "screen" if properties == ["width"] => return Some("100vw".to_owned()),
        "screen" if properties == ["height"] => return Some("100vh".to_owned()),
        _ => {}
    }
    let number = raw.parse::<f64>().ok()?;
    if number < 0.0 {
        return None;
    }
    Some(format_rem(number * theme.spacing_rem()))
}

fn format_rem(value: f64) -> String {
    let rounded = (value * 10_000.0).round() / 10_000.0;
    let mut text = format!("{rounded}");
    if let Some(stripped) = text.strip_suffix(".0") {
        text = stripped.to_owned();
    }
    format!("{text}rem")
}

const BUILTIN_COLORS: &[(&str, &str)] = &[("white", "#fff"), ("black", "#000")];

const BORDER_WIDTHS: &[(&str, &str)] = &[("0", "0px"), ("2", "2px"), ("4", "4px"), ("8", "8px")];

fn colors(base: &str, theme: &Theme) -> Option<Decls> {
    if let Some(raw) = base.strip_prefix("bg-") {
        return color_value(raw, theme).and_then(|value| one("background-color", value));
    }
    if let Some(raw) = base.strip_prefix("text-") {
        return color_value(raw, theme).and_then(|value| one("color", value));
    }
    let raw = base.strip_prefix("border-")?;
    if let Some(width) = lookup(BORDER_WIDTHS, raw) {
        return one("border-width", width);
    }
    color_value(raw, theme).and_then(|value| one("border-color", value))
}

fn color_value(raw: &str, theme: &Theme) -> Option<String> {
    match raw {
        "transparent" => return Some("transparent".to_owned()),
        "current" => return Some("currentcolor".to_owned()),
        _ => {}
    }
    if let Some(value) = lookup(BUILTIN_COLORS, raw) {
        return Some(value.to_owned());
    }
    if let Some(inner) = arbitrary(raw) {
        return Some(inner);
    }
    theme.color(raw)
}

const RADIUS: &[(&str, &str)] = &[
    ("none", "0px"),
    ("xs", "0.125rem"),
    ("sm", "0.25rem"),
    ("md", "0.375rem"),
    ("lg", "0.5rem"),
    ("xl", "0.75rem"),
    ("2xl", "1rem"),
    ("3xl", "1.5rem"),
    ("full", "9999px"),
];

fn radius(base: &str, _theme: &Theme) -> Option<Decls> {
    let raw = base.strip_prefix("rounded-")?;
    let value = arbitrary(raw).or_else(|| lookup(RADIUS, raw).map(str::to_owned))?;
    one("border-radius", value)
}

const SHADOWS: &[(&str, &str)] = &[
    ("2xs", "0 1px rgb(0 0 0 / 0.05)"),
    ("xs", "0 1px 2px 0 rgb(0 0 0 / 0.05)"),
    (
        "sm",
        "0 1px 3px 0 rgb(0 0 0 / 0.1), 0 1px 2px -1px rgb(0 0 0 / 0.1)",
    ),
    (
        "md",
        "0 4px 6px -1px rgb(0 0 0 / 0.1), 0 2px 4px -2px rgb(0 0 0 / 0.1)",
    ),
    (
        "lg",
        "0 10px 15px -3px rgb(0 0 0 / 0.1), 0 4px 6px -4px rgb(0 0 0 / 0.1)",
    ),
    (
        "xl",
        "0 20px 25px -5px rgb(0 0 0 / 0.1), 0 8px 10px -6px rgb(0 0 0 / 0.1)",
    ),
    ("2xl", "0 25px 50px -12px rgb(0 0 0 / 0.25)"),
    ("none", "0 0 #0000"),
];

fn shadow(base: &str, _theme: &Theme) -> Option<Decls> {
    let raw = base.strip_prefix("shadow-")?;
    let value = arbitrary(raw).or_else(|| lookup(SHADOWS, raw).map(str::to_owned))?;
    one("box-shadow", value)
}

fn grid(base: &str, _theme: &Theme) -> Option<Decls> {
    if let Some(raw) = base.strip_prefix("grid-cols-") {
        if let Some(inner) = arbitrary(raw) {
            return one("grid-template-columns", inner);
        }
        let columns = parse_columns(raw)?;
        return one(
            "grid-template-columns",
            format!("repeat({columns}, minmax(0, 1fr))"),
        );
    }
    let raw = base.strip_prefix("col-span-")?;
    let span = parse_columns(raw)?;
    one("grid-column", format!("span {span} / span {span}"))
}

fn parse_columns(raw: &str) -> Option<u8> {
    let value = raw.parse::<u8>().ok()?;
    (1..=12).contains(&value).then_some(value)
}
