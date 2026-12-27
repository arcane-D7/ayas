# ayas-elements

HTML and ARIA schema for Ayas: the single source of truth for `rsx!` validation, the
implicit-role mapping and the accessibility node builder.

The crate has no dependencies. Its tables are generated from `tools/schema/*.json` by
`cargo xtask gen-schema` and checked by the `SCHEMA` gate.

## What it contains

- HTML elements with their element-specific attributes and void flag.
- Global HTML attributes and event handler attributes (`onclick`, `oninput`, ...).
- Concrete ARIA roles with their allowed and prohibited attributes and the
  accessible-name requirement.
- Role rules for implicit roles: fixed, conditional on attribute presence, or mapped by
  attribute value (for example `input` by `type`).
- Lookups and nearest-name suggestions for diagnostics.

## Example

```rust
let button = ayas_elements::element("button").expect("button is in the schema");
assert_eq!(button.implicit_role(&|_| None), Some("button"));

let input = ayas_elements::element("input").expect("input is in the schema");
let role = input.implicit_role(&|name| (name == "type").then(|| "checkbox".to_owned()));
assert_eq!(role, Some("checkbox"));

assert!(ayas_elements::aria_attribute_allowed("button", "aria-pressed"));
assert!(!ayas_elements::aria_attribute_allowed("button", "aria-checked"));
```

## Regenerating the tables

    cargo xtask gen-schema
    cargo xtask gen-schema --check

Edit `tools/schema/html.json` or `tools/schema/aria.json`, never the generated files.
