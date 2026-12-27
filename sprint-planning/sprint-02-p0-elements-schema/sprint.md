# Sprint 02: P0 HTML and ARIA schema generator

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Elements schema |
| **Sprint Goal** | `ayas-elements` ships the generated HTML and ARIA tables with one query API for `rsx!` validation and a11y roles, checked by the `SCHEMA` gate |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Core data / Codegen |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/architecture-review-01.md` section 5, PR 2; section 4.3, 4.10; D-02, D-08 |
| **Depends On** | Sprint 01 (workspace, xtask, ci) |
| **Status** | ✅ Complete, commit 70dd3ed |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

Every ticket must pass its acceptance criteria AND the full health check suite before the sprint commit is made.

## Sprint Goal Statement

The macro (`rsx!`) and the a11y builder need one data source for HTML elements, their
attributes, events and ARIA roles. This sprint creates `crates/ayas-elements` at layer L0
with no dependencies: curated source data in `tools/schema/*.json`, a generator in
`xtask` (`gen-schema`), generated tables marked `@generated`, a small query API with
nearest-name suggestions, and the `SCHEMA` gate added to `cargo xtask ci`.

## Health Check Commands

| Gate | Command |
| --- | --- |
| GATE | `cargo xtask ci` (FMT, CLIPPY, TEST, DEPS, SIZE, DENY, DOC, SCHEMA) |
| FMT | `cargo fmt --all --check` |
| CLIPPY | `cargo clippy --workspace --all-targets -- -D warnings` |
| TEST | `cargo nextest run --workspace` and `cargo test --doc --workspace` |
| DEPS | `cargo xtask check-deps` |
| SIZE | `cargo xtask check-size` |
| DENY | `cargo deny check` |
| DOC | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` |
| SCHEMA | `cargo xtask gen-schema --check` |

Checkpoint artifact: `artifacts/m0/sprint-02.json` written by
`cargo xtask ci --report artifacts/m0/sprint-02.json`.

## Tickets

### S02-001: Schema source data and `gen-schema` command

| Field | Value |
| --- | --- |
| **Ticket ID** | S02-001 |
| **Title** | `tools/schema/html.json`, `tools/schema/aria.json`, `cargo xtask gen-schema [--check]` and the `SCHEMA` gate |
| **Priority** | P0 |
| **Type** | Codegen |
| **Estimated Effort** | M |
| **Source Finding** | Review PR 2; charter 11; finding F-07, F-11 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `tools/schema/html.json`: global attributes, event attributes and elements
      (attributes, void flag, implicit role rule) extracted from WHATWG HTML data
      (`@webref/elements` 2.9.2, `html-element-attributes` 3.5.0) with provenance in
      `tools/schema/README.md`.
- [x] `tools/schema/aria.json`: concrete ARIA roles with allowed and prohibited
      attributes, name requirement, plus the ARIA attribute and global lists
      (`aria-query` 5.3.2, WAI-ARIA 1.2 globals).
- [x] `cargo xtask gen-schema` writes `crates/ayas-elements/src/generated/elements.rs`
      and `aria.rs` with a `// @generated` header; `--check` fails with `out of date` or
      `missing` per file.
- [x] `SCHEMA` gate runs in `cargo xtask ci`; both generated files are listed in
      `xtask/generated.txt`.
- [x] Generator unit tests cover check-before-generate, drift detection, rendering and
      invalid tokens.

### S02-002: Crate `ayas-elements` API

| Field | Value |
| --- | --- |
| **Ticket ID** | S02-002 |
| **Title** | Layer L0 crate: `ElementDef`, `RoleDef`, `RoleRule`, lookups, validation helpers, suggestions |
| **Priority** | P0 |
| **Type** | Core crate |
| **Estimated Effort** | M |
| **Source Finding** | Review 4.1, 4.3, 4.10; D-02 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `crates/ayas-elements` joins the workspace (`members = ["crates/*", "xtask"]`);
      no dependencies; `#![forbid(unsafe_code)]`; workspace lints (`missing_docs`,
      `unwrap_used`, `expect_used`, function limits) apply and pass.
- [x] `element`, `role`, `elements`, `roles`, `global_attributes`, `event_attributes`,
      `aria_attributes`, `global_aria_attributes` lookups via sorted binary search.
- [x] `aria_attribute_allowed(role, attr)` honours role-specific, global and prohibited
      attributes; `attribute_allowed(element, attr)` accepts global, event, `data-*`,
      `aria-*` and element-specific attributes.
- [x] `RoleRule::resolve` supports fixed roles, attribute-presence rules and
      attribute-value maps (for example `input` by `type`).
- [x] `suggest_element`, `suggest_role`, `suggest_attribute` return the nearest known
      name within edit distance 2.
- [x] Crate README and runnable crate docs example (compiled as a doctest).

### S02-003: Schema tests

| Field | Value |
| --- | --- |
| **Ticket ID** | S02-003 |
| **Title** | Integration tests over the generated tables and query helpers |
| **Priority** | P0 |
| **Type** | Tests |
| **Estimated Effort** | S |
| **Source Finding** | Charter 9 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Tests cover element lookup, void flags, implicit role rules (`a`, `input`, `img`),
      role lookup and name requirement, ARIA validation (specific, global, prohibited),
      attribute acceptance, suggestions and sorted/unique table invariants.

### S02-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S02-004 |
| **Title** | Run the gate, commit `artifacts/m0/sprint-02.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m0/sprint-02.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `sprint-overview.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(elements): html + aria schema generator (p0)

- S02-001: schema source data, gen-schema command, SCHEMA gate
- S02-002: ayas-elements crate, model, lookups, validation, suggestions
- S02-003: schema integration tests
- S02-004: gate report artifacts/m0/sprint-02.json"
```
