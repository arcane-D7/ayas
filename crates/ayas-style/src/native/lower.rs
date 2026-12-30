//! Lower utility declarations into the native style subset.

use crate::native::*;

/// A known utility that cannot be represented by native `Style`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnsupportedClass {
    /// Original utility class token.
    pub class: String,
    /// Stable reason, either `variant` or an unsupported CSS property.
    pub reason: String,
}

/// Native style result and diagnostics.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NativeCompiled {
    /// Lowered style.
    pub style: Style,
    /// Unknown utilities, sorted by class name.
    pub unknown: Vec<String>,
    /// Known but unrepresentable utilities, sorted by class name.
    pub unsupported: Vec<UnsupportedClass>,
}

impl NativeCompiled {
    /// Human-readable warnings for unsupported classes in stable order.
    pub fn warnings(&self) -> Vec<String> {
        self.unsupported
            .iter()
            .map(|item| {
                format!(
                    "unsupported native class \"{}\": {}",
                    item.class, item.reason
                )
            })
            .collect()
    }
}

pub(crate) fn apply(
    style: &mut Style,
    property: &str,
    value: &str,
    theme: &crate::Theme,
) -> Result<(), String> {
    if apply_layout(style, property, value)?
        || apply_spacing(style, property, value)?
        || apply_size_color(style, property, value, theme)?
        || apply_text(style, property, value)?
    {
        return Ok(());
    }
    Err(property.to_owned())
}

fn apply_layout(s: &mut Style, p: &str, v: &str) -> Result<bool, String> {
    if apply_overflow(s, p, v)? || apply_display(s, p, v)? || apply_flex(s, p, v)? {
        return Ok(true);
    }
    if matches!(p, "top" | "right" | "bottom" | "left") {
        let index = match p {
            "top" => 0,
            "right" => 1,
            "bottom" => 2,
            _ => 3,
        };
        s.inset[index] = Some(parse_length(v).ok_or_else(|| format!("unsupported value for {p}"))?);
        return Ok(true);
    }
    if matches!(p, "gap" | "row-gap" | "column-gap") {
        s.gap = px(v).ok_or_else(|| format!("unsupported value for {p}"))?;
        return Ok(true);
    }
    Ok(false)
}

fn apply_overflow(s: &mut Style, p: &str, v: &str) -> Result<bool, String> {
    if p != "overflow-y" {
        return Ok(false);
    }
    s.overflow_y = Some(match v {
        "visible" => Overflow::Visible,
        "hidden" => Overflow::Hidden,
        "scroll" => Overflow::Scroll,
        _ => return Err(p.into()),
    });
    Ok(true)
}

fn apply_display(s: &mut Style, p: &str, v: &str) -> Result<bool, String> {
    match p {
        "display" => {
            s.display = Some(match v {
                "block" => Display::Block,
                "inline" => Display::Inline,
                "inline-block" => Display::InlineBlock,
                "flex" => Display::Flex,
                "inline-flex" => Display::InlineFlex,
                "grid" => Display::Grid,
                "none" => Display::None,
                "contents" => Display::Contents,
                "table" => Display::Table,
                _ => return Err(p.into()),
            })
        }
        "position" => {
            s.position = Some(match v {
                "static" => Position::Static,
                "relative" => Position::Relative,
                "absolute" => Position::Absolute,
                "fixed" => Position::Fixed,
                "sticky" => Position::Sticky,
                _ => return Err(p.into()),
            })
        }
        _ => return Ok(false),
    }
    Ok(true)
}
fn apply_flex(s: &mut Style, p: &str, v: &str) -> Result<bool, String> {
    match p {
        "flex-grow" => {
            s.flex_grow = Some(
                v.parse::<f32>()
                    .map_err(|_| format!("unsupported value for {p}"))?,
            )
        }
        "flex-basis" => {
            s.flex_basis =
                Some(parse_length(v).ok_or_else(|| format!("unsupported value for {p}"))?)
        }
        "flex-direction" => {
            s.flex_direction = Some(match v {
                "row" => FlexDirection::Row,
                "column" => FlexDirection::Column,
                "row-reverse" => FlexDirection::RowReverse,
                "column-reverse" => FlexDirection::ColumnReverse,
                _ => return Err(p.into()),
            })
        }
        "flex-wrap" => {
            s.flex_wrap = Some(match v {
                "wrap" => FlexWrap::Wrap,
                "nowrap" => FlexWrap::NoWrap,
                _ => return Err(p.into()),
            })
        }
        "align-items" => {
            s.align_items = Some(match v {
                "flex-start" => AlignItems::FlexStart,
                "center" => AlignItems::Center,
                "flex-end" => AlignItems::FlexEnd,
                "baseline" => AlignItems::Baseline,
                "stretch" => AlignItems::Stretch,
                _ => return Err(p.into()),
            })
        }
        "justify-content" => {
            s.justify_content = Some(match v {
                "flex-start" => JustifyContent::FlexStart,
                "center" => JustifyContent::Center,
                "flex-end" => JustifyContent::FlexEnd,
                "space-between" => JustifyContent::SpaceBetween,
                "space-around" => JustifyContent::SpaceAround,
                "space-evenly" => JustifyContent::SpaceEvenly,
                _ => return Err(p.into()),
            })
        }
        _ => return Ok(false),
    }
    Ok(true)
}

fn apply_spacing(s: &mut Style, p: &str, v: &str) -> Result<bool, String> {
    let x = || px(v).ok_or_else(|| format!("unsupported value for {p}"));
    match p {
        "padding" => set_edges(&mut s.padding, v)?,
        "padding-inline" => {
            let n = x()?;
            s.padding.left = n;
            s.padding.right = n;
        }
        "padding-block" => {
            let n = x()?;
            s.padding.top = n;
            s.padding.bottom = n;
        }
        "padding-top" => s.padding.top = x()?,
        "padding-right" => s.padding.right = x()?,
        "padding-bottom" => s.padding.bottom = x()?,
        "padding-left" => s.padding.left = x()?,
        "margin" => set_edges(&mut s.margin, v)?,
        "margin-inline" => {
            let n = x()?;
            s.margin.left = n;
            s.margin.right = n;
        }
        "margin-block" => {
            let n = x()?;
            s.margin.top = n;
            s.margin.bottom = n;
        }
        "margin-top" => s.margin.top = x()?,
        "margin-right" => s.margin.right = x()?,
        "margin-bottom" => s.margin.bottom = x()?,
        "margin-left" => s.margin.left = x()?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn apply_size_color(s: &mut Style, p: &str, v: &str, t: &crate::Theme) -> Result<bool, String> {
    let bad = || format!("unsupported value for {p}");
    match p {
        "width" => s.width = Some(parse_length(v).ok_or_else(bad)?),
        "height" => s.height = Some(parse_length(v).ok_or_else(bad)?),
        "min-width" => s.min_width = Some(parse_length(v).ok_or_else(bad)?),
        "max-width" => s.max_width = Some(parse_length(v).ok_or_else(bad)?),
        "min-height" => s.min_height = Some(parse_length(v).ok_or_else(bad)?),
        "max-height" => s.max_height = Some(parse_length(v).ok_or_else(bad)?),
        "background-color" => s.background = Some(Color::parse_css(v, t).ok_or_else(bad)?),
        "color" => s.color = Some(Color::parse_css(v, t).ok_or_else(bad)?),
        "border-color" => s.border_color = Some(Color::parse_css(v, t).ok_or_else(bad)?),
        "border-width" => set_edges(&mut s.border_width, v)?,
        "border-radius" => set_corners(&mut s.radius, px(v).ok_or_else(bad)?),
        "opacity" => s.opacity = Some(v.parse::<f32>().map_err(|_| bad())?),
        _ => return Ok(false),
    }
    Ok(true)
}

fn apply_text(s: &mut Style, p: &str, v: &str) -> Result<bool, String> {
    let bad = || format!("unsupported value for {p}");
    match p {
        "font-size" => s.font_size = Some(px(v).ok_or_else(bad)?),
        "font-weight" => s.font_weight = Some(v.parse().map_err(|_| bad())?),
        "line-height" => {
            s.line_height = Some(
                v.parse::<f32>()
                    .or_else(|_| px(v).ok_or(()))
                    .map_err(|_| bad())?,
            )
        }
        "text-align" => {
            s.text_align = Some(match v {
                "left" => TextAlign::Left,
                "center" => TextAlign::Center,
                "right" => TextAlign::Right,
                "justify" => TextAlign::Justify,
                "start" => TextAlign::Start,
                "end" => TextAlign::End,
                _ => return Err(p.into()),
            })
        }
        "text-transform" => {
            s.text_transform = Some(match v {
                "none" => TextTransform::None,
                "uppercase" => TextTransform::Uppercase,
                "lowercase" => TextTransform::Lowercase,
                "capitalize" => TextTransform::Capitalize,
                _ => return Err(p.into()),
            })
        }
        _ => return Ok(false),
    }
    Ok(true)
}
fn px(value: &str) -> Option<f32> {
    match parse_length(value)? {
        Length::Px(x) => Some(x),
        _ => None,
    }
}
fn set_edges(edges: &mut Edges, value: &str) -> Result<(), String> {
    let x = px(value).ok_or_else(|| "unsupported spacing value".to_owned())?;
    edges.top = x;
    edges.right = x;
    edges.bottom = x;
    edges.left = x;
    Ok(())
}
fn set_corners(c: &mut Corners, x: f32) {
    c.top_left = x;
    c.top_right = x;
    c.bottom_right = x;
    c.bottom_left = x;
}
