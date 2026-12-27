# Schema sources

`html.json` and `aria.json` are the curated source data for the generated tables in
`crates/ayas-elements/src/generated/`. `cargo xtask gen-schema` renders them; the
`SCHEMA` gate (`cargo xtask gen-schema --check`) fails when the checked-in Rust tables
drift from this data.

## Provenance (M0, 2026-12-27)

- `html.json`: element names from the WHATWG HTML Standard through the npm package
  `@webref/elements` 2.9.2; element attribute lists from the npm package
  `html-element-attributes` 3.5.0 (global attributes come from its `*` entry). Curated:
  obsolete elements and legacy presentational attributes were removed, `role` was added
  to the global list, and the implicit role rules follow the HTML-AAM mapping for the
  elements listed in `tools/schema/html.json`.
- `aria.json`: concrete roles, allowed role properties and `accessibleNameRequired` from
  the npm package `aria-query` 5.3.2; the global ARIA attribute list is the WAI-ARIA 1.2
  set of global states and properties. Abstract roles are excluded. `allowed` lists the
  role-specific properties (global attributes are handled separately) and `prohibited`
  lists the properties forbidden on that role.

The JSON files are the source of truth checked into the repository; the npm packages were
only used at extraction time and are not build or runtime dependencies.

## Limits of the M0 schema

- The element set is the HTML Standard living set minus obsolete elements; MathML and SVG
  elements are not included yet.
- Implicit roles are static rules (fixed role, presence of an attribute, or a role map by
  attribute value); contextual cases such as `header` and `footer` inside a section, or
  `section` without an accessible name, resolve to the simple mapping.
- ARIA role properties reflect `aria-query` 5.3.2 (ARIA 1.2). Later WAI-ARIA revisions
  are not included yet.
