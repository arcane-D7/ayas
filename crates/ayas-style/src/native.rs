//! Typed native style values and CSS color/length parsing.

#[path = "native/lower.rs"]
pub(crate) mod lower;
pub use lower::{NativeCompiled, UnsupportedClass};

use crate::theme::Theme;

/// CSS color represented as 8-bit sRGBA channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel.
    pub a: u8,
}

/// Pixel, percentage, or automatic length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Length {
    /// Absolute CSS pixel value.
    Px(f32),
    /// Percentage value, where 100 means 100 percent.
    Percent(f32),
    /// Intrinsic automatic sizing.
    Auto,
}

/// Four side values in top, right, bottom, left order.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Edges {
    /// Top edge.
    pub top: f32,
    /// Right edge.
    pub right: f32,
    /// Bottom edge.
    pub bottom: f32,
    /// Left edge.
    pub left: f32,
}

/// Four corner radii in clockwise order from top left.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Corners {
    /// Top-left radius.
    pub top_left: f32,
    /// Top-right radius.
    pub top_right: f32,
    /// Bottom-right radius.
    pub bottom_right: f32,
    /// Bottom-left radius.
    pub bottom_left: f32,
}

/// CSS display mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Display {
    /// Block formatting context.
    Block,
    /// Inline formatting context.
    Inline,
    /// Inline block formatting context.
    InlineBlock,
    /// Flex formatting context.
    Flex,
    /// Inline flex formatting context.
    InlineFlex,
    /// Grid formatting context.
    Grid,
    /// Hidden display mode.
    None,
    /// Contents display mode.
    Contents,
    /// Table display mode.
    Table,
}
/// CSS positioning mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    /// Normal static flow.
    Static,
    /// Relative positioning.
    Relative,
    /// Absolute positioning.
    Absolute,
    /// Fixed positioning.
    Fixed,
    /// Sticky positioning.
    Sticky,
}
/// Flex main-axis direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexDirection {
    /// Left to right row.
    Row,
    /// Top to bottom column.
    Column,
    /// Reversed row.
    RowReverse,
    /// Reversed column.
    ColumnReverse,
}
/// Flex wrapping mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexWrap {
    /// Allow wrapping.
    Wrap,
    /// Prevent wrapping.
    NoWrap,
}
/// Flex cross-axis alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignItems {
    /// Align to flex start.
    FlexStart,
    /// Center alignment.
    Center,
    /// Align to flex end.
    FlexEnd,
    /// Baseline alignment.
    Baseline,
    /// Stretch alignment.
    Stretch,
}
/// Flex main-axis alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JustifyContent {
    /// Align to flex start.
    FlexStart,
    /// Center alignment.
    Center,
    /// Align to flex end.
    FlexEnd,
    /// Spread with equal gaps.
    SpaceBetween,
    /// Spread with half-size outer gaps.
    SpaceAround,
    /// Spread with equal gaps including edges.
    SpaceEvenly,
}
/// Text alignment mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAlign {
    /// Left alignment.
    Left,
    /// Center alignment.
    Center,
    /// Right alignment.
    Right,
    /// Justified alignment.
    Justify,
    /// Inline start alignment.
    Start,
    /// Inline end alignment.
    End,
}
/// Text transformation mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextTransform {
    /// No transformation.
    None,
    /// Uppercase text.
    Uppercase,
    /// Lowercase text.
    Lowercase,
    /// Capitalize words.
    Capitalize,
}

/// Vertical overflow behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Overflow {
    /// Content extends visibly beyond its bounds.
    Visible,
    /// Content is clipped without scrolling.
    Hidden,
    /// Content is clipped and can be scrolled.
    Scroll,
}

/// Native subset produced by lowering utility classes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Style {
    /// Vertical overflow behaviour, absent means visible.
    pub overflow_y: Option<Overflow>,
    /// Display mode.
    pub display: Option<Display>,
    /// Positioning mode.
    pub position: Option<Position>,
    /// CSS insets in top, right, bottom, left order.
    pub inset: [Option<Length>; 4],
    /// Flex grow factor.
    pub flex_grow: Option<f32>,
    /// Flex basis used before free-space distribution.
    pub flex_basis: Option<Length>,
    /// Flex main-axis direction.
    pub flex_direction: Option<FlexDirection>,
    /// Flex wrapping mode.
    pub flex_wrap: Option<FlexWrap>,
    /// Cross-axis alignment.
    pub align_items: Option<AlignItems>,
    /// Main-axis alignment.
    pub justify_content: Option<JustifyContent>,
    /// Uniform gap in pixels.
    pub gap: f32,
    /// Padding edges in pixels.
    pub padding: Edges,
    /// Margin edges in pixels.
    pub margin: Edges,
    /// Width in pixels, percentage, or auto.
    pub width: Option<Length>,
    /// Height in pixels, percentage, or auto.
    pub height: Option<Length>,
    /// Minimum width.
    pub min_width: Option<Length>,
    /// Maximum width.
    pub max_width: Option<Length>,
    /// Minimum height.
    pub min_height: Option<Length>,
    /// Maximum height.
    pub max_height: Option<Length>,
    /// Background color.
    pub background: Option<Color>,
    /// Foreground color.
    pub color: Option<Color>,
    /// Border color.
    pub border_color: Option<Color>,
    /// Border widths in pixels.
    pub border_width: Edges,
    /// Corner radii in pixels.
    pub radius: Corners,
    /// Element opacity from zero to one.
    pub opacity: Option<f32>,
    /// Font size in pixels.
    pub font_size: Option<f32>,
    /// Font weight.
    pub font_weight: Option<u16>,
    /// Line height in pixels or unitless multiplier as supplied by the utility.
    pub line_height: Option<f32>,
    /// Text alignment.
    pub text_align: Option<TextAlign>,
    /// Text transformation.
    pub text_transform: Option<TextTransform>,
}

impl Color {
    /// Parse a CSS color, resolving `var(--token)` from a theme.
    pub fn parse_css(value: &str, theme: &Theme) -> Option<Self> {
        parse_color(value, theme)
    }
}

/// Parse a CSS color, resolving `var(--token)` from a theme.
pub fn parse_color(value: &str, theme: &Theme) -> Option<Color> {
    let value = value.trim();
    if let Some(inner) = value.strip_prefix("var(").and_then(|v| v.strip_suffix(')')) {
        return parse_color(theme.token(inner.trim())?, theme);
    }
    match value.to_ascii_lowercase().as_str() {
        "white" => {
            return Some(Color {
                r: 255,
                g: 255,
                b: 255,
                a: 255,
            });
        }
        "black" => {
            return Some(Color {
                r: 0,
                g: 0,
                b: 0,
                a: 255,
            });
        }
        "transparent" => {
            return Some(Color {
                r: 0,
                g: 0,
                b: 0,
                a: 0,
            });
        }
        _ => {}
    }
    if let Some(hex) = value.strip_prefix('#') {
        return parse_hex(hex);
    }
    if value.starts_with("rgb(") || value.starts_with("rgba(") {
        return parse_rgb(value);
    }
    if value.starts_with("oklch(") {
        return parse_oklch(value);
    }
    None
}

/// Parse px, rem (16 px baseline), percent, or auto lengths.
pub fn parse_length(value: &str) -> Option<Length> {
    let value = value.trim();
    if value == "auto" {
        return Some(Length::Auto);
    }
    if let Some(raw) = value.strip_suffix("px") {
        return finite(raw).map(Length::Px);
    }
    if let Some(raw) = value.strip_suffix("rem") {
        return finite(raw).map(|v| Length::Px(v * 16.0));
    }
    if let Some(raw) = value.strip_suffix('%') {
        return finite(raw).map(Length::Percent);
    }
    None
}

fn finite(raw: &str) -> Option<f32> {
    let value = raw.trim().parse::<f32>().ok()?;
    value.is_finite().then_some(value)
}
fn parse_hex(hex: &str) -> Option<Color> {
    let expand = |c: char| u8::from_str_radix(&format!("{c}{c}"), 16).ok();
    match hex.len() {
        3 => {
            let mut it = hex.chars();
            Some(Color {
                r: expand(it.next()?)?,
                g: expand(it.next()?)?,
                b: expand(it.next()?)?,
                a: 255,
            })
        }
        6 | 8 => {
            let bytes: Vec<u8> = (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
                .collect::<Option<_>>()?;
            Some(Color {
                r: bytes[0],
                g: bytes[1],
                b: bytes[2],
                a: *bytes.get(3).unwrap_or(&255),
            })
        }
        _ => None,
    }
}
fn parse_rgb(value: &str) -> Option<Color> {
    let inside = value.split_once('(')?.1.strip_suffix(')')?.trim();
    let (channels, alpha) = if let Some((channels, alpha)) = inside.split_once('/') {
        (channels, Some(alpha.trim()))
    } else {
        let values: Vec<&str> = inside.split(',').map(str::trim).collect();
        if values.len() == 4 {
            ("", Some(values[3]))
        } else {
            (inside, None)
        }
    };
    let (channels, alpha) = if channels.is_empty() {
        let values: Vec<&str> = inside.split(',').map(str::trim).collect();
        (values[..3].join(" "), alpha)
    } else {
        (channels.to_owned(), alpha)
    };
    let parts: Vec<&str> = channels
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|p| !p.is_empty())
        .collect();
    if parts.len() != 3 {
        return None;
    }
    let channel = |s: &str| {
        if let Some(v) = s.strip_suffix('%') {
            finite(v).map(|x| (x * 2.55).round().clamp(0.0, 255.0) as u8)
        } else {
            finite(s).map(|x| x.round().clamp(0.0, 255.0) as u8)
        }
    };
    Some(Color {
        r: channel(parts[0])?,
        g: channel(parts[1])?,
        b: channel(parts[2])?,
        a: alpha.map(parse_alpha).unwrap_or(Some(255))?,
    })
}
fn parse_alpha(raw: &str) -> Option<u8> {
    if let Some(v) = raw.strip_suffix('%') {
        finite(v).map(|x| (x * 2.55).round().clamp(0.0, 255.0) as u8)
    } else {
        finite(raw).map(|x| (x * 255.0).round().clamp(0.0, 255.0) as u8)
    }
}
fn parse_oklch(value: &str) -> Option<Color> {
    let inside = value.split_once('(')?.1.strip_suffix(')')?;
    let (parts, alpha) = inside
        .split_once('/')
        .map_or((inside, None), |(p, a)| (p, Some(a.trim())));
    let nums: Vec<f64> = parts
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()?;
    if nums.len() != 3 || nums.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let (l, c, h) = (nums[0], nums[1], nums[2].to_radians());
    let a = c * h.cos();
    let b = c * h.sin();
    let ll = (l + 0.3963377774 * a + 0.2158037573 * b).powi(3);
    let mm = (l - 0.1055613458 * a - 0.0638541728 * b).powi(3);
    let ss = (l - 0.0894841775 * a - 1.2914855480 * b).powi(3);
    let rgb = [
        4.0767416621 * ll - 3.3077115913 * mm + 0.2309699292 * ss,
        -1.2684380046 * ll + 2.6097574011 * mm - 0.3413193965 * ss,
        -0.0041960863 * ll - 0.7034186147 * mm + 1.7076147010 * ss,
    ];
    let channel = |v: f64| {
        ((if v <= 0.0031308 {
            12.92 * v
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        })
        .clamp(0.0, 1.0)
            * 255.0)
            .round() as u8
    };
    Some(Color {
        r: channel(rgb[0]),
        g: channel(rgb[1]),
        b: channel(rgb[2]),
        a: alpha.map(parse_alpha).unwrap_or(Some(255))?,
    })
}
