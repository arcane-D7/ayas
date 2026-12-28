# ayas-style

Tailwind-v4-style theme and utility engine (v0).

## What it does

- `Theme::parse(css)`: reads `@theme { --token: value; }` blocks into sorted tokens.
- `scan_source(source)`: extracts class tokens from literal `class="..."` attributes
  in `.rs`/`.rsx` sources, skipping line and block comments.
- `StyleEngine::compile(&classes)`: emits deterministic CSS: `:root` variables for the
  theme, then one rule per class sorted by media query and class token. Unknown classes
  are reported in `Compiled::unknown`; `compile_strict` turns them into
  `StyleError::UnknownClasses`.

## Utility subset (v0)

- Display, position, flex direction/wrap/alignment, text alignment/transform and
  decoration, font weights and families, line heights.
- Spacing scale (`p`, `px`, `py`, `pt/pr/pb/pl`, `m` variants, `gap` variants), sizing
  (`w`, `h`, `size`, `max-w`), numeric values use the `--spacing` token (default
  `0.25rem`); `auto`, `full`, `screen`, `px` keywords supported.
- Colors from `@theme` tokens (`--color-<name>`): `bg-*`, `text-*`, `border-*`, plus
  `transparent`, `current`, `white` and `black`. Font-size tokens (`text-sm`, ...)
  win over colors for `text-*`.
- Radius and shadow tokens, border widths, `grid-cols-<n>` (1 to 12), `col-span-<n>`.
- Variants: `hover`, `focus`, `focus-visible`, `active`, `disabled`, `dark`, `sm`,
  `md`, `lg`, `xl`, `2xl`, including stacked variants (`md:hover:`).
- Arbitrary values: `p-[13px]`, `bg-[var(--brand)]`, `text-[#ff0000]`, `grid-cols-[...]`;
  underscores inside brackets become spaces.
- `!` important suffix and `/` opacity modifiers are not supported yet; they are
  reported as unknown classes.

## Limits (v0)

- No `@apply`, `@utility`, `@custom-variant` or `@import` yet; only `@theme` parsing.
- No palette beyond the theme tokens and four keywords; no dark theme class strategy
  (the `dark:` variant uses `prefers-color-scheme`).
- The utility values follow the Tailwind v4 defaults but are not yet verified against
  the official CLI oracle (CI oracle job lands with M1).
- The scanner only finds literal `class="..."` strings; dynamic classes need a
  safelist (not implemented yet).

## Example

```rust
use ayas_style::{StyleEngine, Theme};

let theme = Theme::parse("@theme { --color-primary: oklch(0.62 0.19 250); }").expect("theme");
let engine = StyleEngine::new(theme);
let compiled = engine.compile(&["p-4".to_owned(), "bg-primary".to_owned()]);
assert!(compiled.css.contains("--color-primary"));
assert!(compiled.css.contains("padding: 1rem;"));
```

## Native style contract

`StyleEngine::compile_native` lowers the utility declarations supported by the CSS
engine into a typed `Style`. The native contract covers display and flex basics,
spacing, sizing, colors, border width and radius, and text size, weight, line height,
alignment and transform. Unsupported known declarations and variants are returned in
`NativeCompiled::unsupported`; callers should surface `warnings()` as build warnings
for native targets. Unknown utilities remain in `NativeCompiled::unknown`.

CSS colors resolve `var(--token)` through `Theme::token`. Hex, rgb/rgba and oklch
colors are converted to 8-bit sRGBA. Length parsing uses a fixed 16 px per rem
baseline, independent of the theme spacing scale. Native values outside this subset,
such as shadows and grid templates, are not lowered.