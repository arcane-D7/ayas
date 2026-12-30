//! Tests for native style values and utility lowering.
#![allow(clippy::expect_used)]

use ayas_style::{
    Color, Display, FlexDirection, JustifyContent, Length, StyleEngine, Theme, parse_length,
};

#[test]
fn parses_color_forms_and_theme_variables() {
    let theme = Theme::parse("@theme { --color-primary: oklch(0.62 0.19 250); }").expect("theme");
    assert_eq!(
        Color::parse_css("#abc", &theme),
        Some(Color {
            r: 170,
            g: 187,
            b: 204,
            a: 255
        })
    );
    assert_eq!(
        Color::parse_css("#11223380", &theme).map(|c| c.a),
        Some(128)
    );
    assert_eq!(
        Color::parse_css("rgb(100% 0% 0%)", &theme),
        Some(Color {
            r: 255,
            g: 0,
            b: 0,
            a: 255
        })
    );
    assert_eq!(
        Color::parse_css("rgba(0, 0, 255, 0.5)", &theme).map(|c| c.a),
        Some(128)
    );
    assert_eq!(
        Color::parse_css("var(--color-primary)", &theme),
        Color::parse_css("oklch(0.62 0.19 250)", &theme)
    );
    assert_eq!(
        Color::parse_css("transparent", &theme).map(|c| c.a),
        Some(0)
    );
    assert_eq!(Color::parse_css("not-a-color", &theme), None);
}

#[test]
fn parses_length_units_with_sixteen_pixel_rem_base() {
    assert_eq!(parse_length("2rem"), Some(Length::Px(32.0)));
    assert_eq!(parse_length("12px"), Some(Length::Px(12.0)));
    assert_eq!(parse_length("50%"), Some(Length::Percent(50.0)));
    assert_eq!(parse_length("auto"), Some(Length::Auto));
    assert_eq!(parse_length("calc(1px)"), None);
}

#[test]
fn lowers_real_utility_declarations_and_reports_diagnostics() {
    let theme = Theme::parse("@theme { --color-primary: oklch(0.62 0.19 250); }").expect("theme");
    let engine = StyleEngine::new(theme);
    let classes = [
        "p-4",
        "bg-primary",
        "text-white",
        "rounded-xl",
        "flex",
        "flex-col",
        "items-center",
        "justify-between",
        "gap-2",
        "text-lg",
        "font-bold",
        "w-full",
        "border",
        "border-primary",
        "md:flex",
        "shadow-md",
        "unknown",
    ];
    let result =
        engine.compile_native(&classes.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
    assert_native_values(&result);
    assert_eq!(result.unknown, vec!["unknown"]);
    assert_eq!(
        result
            .unsupported
            .iter()
            .map(|u| u.class.as_str())
            .collect::<Vec<_>>(),
        vec!["md:flex", "shadow-md"]
    );
    assert_eq!(
        result.warnings()[0],
        "unsupported native class \"md:flex\": variant"
    );
}

fn assert_native_values(result: &ayas_style::NativeCompiled) {
    assert_eq!(result.style.display, Some(Display::Flex));
    assert_eq!(result.style.flex_direction, Some(FlexDirection::Column));
    assert_eq!(
        result.style.justify_content,
        Some(JustifyContent::SpaceBetween)
    );
    assert_eq!(result.style.padding.left, 16.0);
    assert_eq!(result.style.gap, 8.0);
    assert_eq!(result.style.width, Some(Length::Percent(100.0)));
    assert_eq!(result.style.border_width.left, 1.0);
    assert_eq!(result.style.font_size, Some(18.0));
}

#[test]
fn lowers_native_overflow_utilities_without_warnings() {
    let engine = StyleEngine::new(Theme::new());
    let compiled = engine.compile_native(&[
        "h-[200px]".into(),
        "overflow-y-auto".into(),
        "flex-1".into(),
    ]);
    assert_eq!(compiled.style.height, Some(Length::Px(200.0)));
    assert_eq!(
        compiled.style.overflow_y,
        Some(ayas_style::Overflow::Scroll)
    );
    assert_eq!(compiled.style.flex_grow, Some(1.0));
    assert!(compiled.unknown.is_empty());
    assert!(compiled.warnings().is_empty());
}

#[test]
fn style_edges_and_corners_default_to_zero() {
    let style = ayas_style::Style::default();
    assert_eq!(style.padding.top, 0.0);
    assert_eq!(style.margin.left, 0.0);
    assert_eq!(style.radius.bottom_right, 0.0);
}

#[test]
fn sorted_class_order_controls_last_writer() {
    let engine = StyleEngine::new(Theme::new());
    let result = engine.compile_native(&["p-2".into(), "p-4".into()]);
    assert_eq!(result.style.padding.top, 16.0);
}
