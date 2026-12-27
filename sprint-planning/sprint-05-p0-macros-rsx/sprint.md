# Sprint 05: P0 `rsx!` parser and schema errors

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Macro `rsx!` |
| **Sprint Goal** | `ayas-macros` parses `rsx!`/`rsx_file!` into `ayas-core` nodes and rejects unknown elements, attributes, roles and ARIA at compile time with spanned, suggested errors pinned by trybuild |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Proc macro |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/architecture-review-01.md` section 5, PR 5; section 4.3; D-02, D-18 |
| **Depends On** | Sprint 02 (`ayas-elements`), sprint 04 (`ayas-core`) |
| **Status** | ✅ Complete, commit fcf13b0 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

Same as sprint 04: `cargo xtask ci` (FMT, CLIPPY, TEST, DEPS, SIZE, DENY, DOC,
SCHEMA, SNAP). Checkpoint artifact: `artifacts/m0/sprint-05.json`.
Acceptance scripts for trybuild: `TRYBUILD=overwrite cargo test -p ayas-macros --test ui`.

## Tickets

### S05-001: Core conversions for generated code

| Field | Value |
| --- | --- |
| **Ticket ID** | S05-001 |
| **Title** | `IntoNode`, `IntoAttr`, `IntoOptionalAttrText`, `Element::optional_attr`, `Element::attr_list`, `NodeData: Debug` |
| **Priority** | P0 |
| **Type** | Core API |
| **Estimated Effort** | S |
| **Source Finding** | Review 4.3 (dynamic attrs, spreads, children) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `IntoNode` for `Node`, `&'static str`, `String`, `Cow<'static, str>`, `Vec<Node>`, `Option<T>`.
- [x] `IntoAttr` (strings, bool, options, `AttrValue`) through `Attr::from_value`.
- [x] `IntoOptionalAttrText` for dynamic attribute closures (strings, bool, options).
- [x] `Element::optional_attr` and `Element::attr_list`; `NodeData` implements `Debug`.

### S05-002: `rsx!` and `rsx_file!`

| Field | Value |
| --- | --- |
| **Ticket ID** | S05-002 |
| **Title** | Parser and codegen for elements, attributes, children, fragments, classes, keys, events, spreads |
| **Priority** | P0 |
| **Type** | Proc macro |
| **Estimated Effort** | M |
| **Source Finding** | Review 4.3 (parser rules v1) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Elements, self-closing tags, void elements (`<br>` and `<br />`), closing-tag checks.
- [x] Attributes: literals, `{expr}`, booleans, `key` (`value` or expr), event attributes (closure only), spreads `{..expr}`.
- [x] Repeated `class` concatenates; dynamic class closures are merged into one dynamic attribute.
- [x] Children: elements, string literals, `{expr}` through `IntoNode`, closures become `Node::dynamic` slots, `<>...</>` fragments.
- [x] `rsx_file!("path")` resolves the path from `CARGO_MANIFEST_DIR` and runs the same parser.
- [x] Generated code resolves the runtime crate: `::ayas` when the facade is a dependency, else `::ayas_core`.
- [x] Crate dependencies: only `syn`, `quote`, `proc-macro2`, `proc-macro-crate`, `ayas-elements`; `ayas-core`/`ayas-reactive`/`trybuild` are dev-dependencies for tests.

### S05-003: Schema and ARIA validation with trybuild snapshots

| Field | Value |
| --- | --- |
| **Ticket ID** | S05-003 |
| **Title** | Compile errors with spans and nearest-name suggestions |
| **Priority** | P0 |
| **Type** | Diagnostics |
| **Estimated Effort** | M |
| **Source Finding** | Finding F-04; D-02 (nearest valid name); review 4.3; charter 9 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Unknown element, unknown attribute, unknown ARIA attribute, unknown role: error with suggestion.
- [x] `aria-*` allowed check against the explicit literal role, else the fixed implicit role, else global ARIA only; dynamic `role` skips the role-specific check.
- [x] Component tags rejected in M0 with a clear message; `role` literal validated as a single known role.
- [x] trybuild compile-fail snapshots: unknown element/attribute/role/aria, aria not allowed, aria without role, closing tag mismatch, void closing tag, component tag, event literal; one pass fixture.

### S05-004: `rsx!` integration tests

| Field | Value |
| --- | --- |
| **Ticket ID** | S05-004 |
| **Title** | Integration tests over expansions (signals, classes, attrs, spreads, keys, events, fragments, `rsx_file!`) |
| **Priority** | P0 |
| **Type** | Tests |
| **Estimated Effort** | S |
| **Source Finding** | Charter 9 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] 12 integration tests in `crates/ayas-macros/tests/rsx.rs` including a reactive signal test (dynamic class and dynamic child follow `count.set`).

### S05-005: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S05-005 |
| **Title** | Run the gate, commit `artifacts/m0/sprint-05.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m0/sprint-05.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `sprint-overview.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(macros): rsx! parser + schema errors (p0)

- S05-001: core IntoNode/IntoAttr conversions for generated code
- S05-002: rsx! and rsx_file! parser and codegen
- S05-003: schema and ARIA validation, trybuild snapshots
- S05-004: rsx! integration tests
- S05-005: gate report artifacts/m0/sprint-05.json"
```
