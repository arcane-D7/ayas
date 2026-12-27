//! Integration tests and golden snapshots for the style engine.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use ayas_style::{StyleEngine, StyleError, Theme, scan_source};

const THEME_CSS: &str = r#"
@import "tailwindcss";
@theme {
  --color-primary: oklch(0.62 0.19 250);
  --color-muted: oklch(0.9 0.01 250);
  --spacing: 0.25rem;
}
"#;

fn theme() -> Theme {
    Theme::parse(THEME_CSS).expect("theme")
}

fn classes(list: &[&str]) -> Vec<String> {
    list.iter().map(|class| (*class).to_owned()).collect()
}

#[test]
fn snapshot_theme_and_utilities() {
    let engine = StyleEngine::new(theme());
    let compiled = engine.compile(&classes(&[
        "mx-auto",
        "max-w-3xl",
        "p-6",
        "text-2xl",
        "font-semibold",
        "text-primary",
        "bg-primary",
        "rounded-xl",
        "flex",
        "items-center",
        "gap-4",
    ]));
    assert!(compiled.unknown.is_empty(), "{:?}", compiled.unknown);
    insta::assert_snapshot!(compiled.css);
}

#[test]
fn snapshot_variants_and_arbitrary_values() {
    let engine = StyleEngine::new(theme());
    let compiled = engine.compile(&classes(&[
        "hover:bg-primary",
        "focus-visible:bg-muted",
        "md:flex",
        "md:hover:bg-primary",
        "dark:bg-black",
        "p-[13px]",
        "text-[#ff0000]",
        "bg-[var(--brand)]",
        "grid-cols-3",
        "rounded-[10px]",
        "disabled:underline",
    ]));
    assert!(compiled.unknown.is_empty(), "{:?}", compiled.unknown);
    insta::assert_snapshot!(compiled.css);
}

#[test]
fn snapshot_layout_typography_and_borders() {
    let engine = StyleEngine::new(theme());
    let compiled = engine.compile(&classes(&[
        "grid",
        "grid-cols-12",
        "col-span-4",
        "justify-between",
        "w-full",
        "h-screen",
        "max-w-prose",
        "border",
        "border-2",
        "border-primary",
        "shadow-lg",
        "shadow",
        "font-mono",
        "leading-tight",
        "uppercase",
        "line-through",
    ]));
    assert!(compiled.unknown.is_empty(), "{:?}", compiled.unknown);
    insta::assert_snapshot!(compiled.css);
}

#[test]
fn reports_unknown_classes() {
    let engine = StyleEngine::new(theme());
    let compiled = engine.compile(&classes(&[
        "p-4",
        "not-a-class",
        "bg-missing",
        "hover:unknown-util",
        "bg-primary/80",
    ]));
    assert_eq!(
        compiled.unknown,
        vec![
            "bg-missing",
            "bg-primary/80",
            "hover:unknown-util",
            "not-a-class"
        ]
    );
    assert!(compiled.css.contains("padding: 1rem;"));
    assert!(!compiled.css.contains("not-a-class"));
}

#[test]
fn strict_compilation_fails_on_unknown_classes() {
    let engine = StyleEngine::new(theme());
    let error = engine
        .compile_strict(&classes(&["p-4", "made-up"]))
        .expect_err("strict");
    assert_eq!(
        error,
        StyleError::UnknownClasses(vec!["made-up".to_owned()])
    );
    let good = engine
        .compile_strict(&classes(&["p-4"]))
        .expect("strict ok");
    assert!(good.contains("padding: 1rem;"));
}

#[test]
fn uses_the_theme_spacing_token() {
    let theme = Theme::parse("@theme { --spacing: 0.5rem; }").expect("theme");
    let engine = StyleEngine::new(theme);
    let compiled = engine.compile(&classes(&["p-4", "gap-0.5"]));
    assert!(compiled.css.contains("padding: 2rem;"));
    assert!(compiled.css.contains("gap: 0.25rem;"));
}

#[test]
fn default_theme_emits_no_root_block_and_no_theme_variables() {
    let engine = StyleEngine::new(Theme::new());
    let compiled = engine.compile(&classes(&["p-1", "mt-0", "px-2.5"]));
    assert!(!compiled.css.contains(":root"));
    assert!(compiled.css.contains("padding: 0.25rem;"));
    assert!(compiled.css.contains("margin-top: 0rem;"));
    assert!(compiled.css.contains("padding-inline: 0.625rem;"));
}

#[test]
fn deduplicates_classes_and_handles_empty_input() {
    let engine = StyleEngine::new(theme());
    let compiled = engine.compile(&classes(&["p-4", "p-4", ""]));
    assert_eq!(compiled.css.matches(".p-4 {").count(), 1);
    let empty = engine.compile(&[]);
    assert!(empty.unknown.is_empty());
    assert!(empty.css.starts_with(":root {"));
}

#[test]
fn scans_rsx_source_into_classes() {
    let source = r#"
        fn page() {
            rsx! {
                <main class="mx-auto max-w-3xl p-6">
                    <h1 class="text-2xl font-semibold" id="title">"Ayas"</h1>
                    <button class="rounded-xl bg-primary hover:bg-primary">"Go"</button>
                </main>
            }
        }
    "#;
    let scanned = scan_source(source);
    let engine = StyleEngine::new(theme());
    let compiled = engine.compile(&scanned);
    assert!(compiled.unknown.is_empty(), "{:?}", compiled.unknown);
    assert!(compiled.css.contains(".mx-auto {"));
    assert!(compiled.css.contains(".hover\\:bg-primary:hover {"));
}

#[test]
fn duplicate_theme_tokens_override_earlier_values() {
    let theme = Theme::parse(
        "@theme { --color-primary: red; } @theme { --color-primary: oklch(0.6 0.2 250); }",
    )
    .expect("theme");
    let engine = StyleEngine::new(theme);
    let compiled = engine.compile(&classes(&["bg-primary"]));
    assert!(
        compiled
            .css
            .contains("--color-primary: oklch(0.6 0.2 250);")
    );
    assert!(
        compiled
            .css
            .contains("background-color: var(--color-primary);")
    );
}
