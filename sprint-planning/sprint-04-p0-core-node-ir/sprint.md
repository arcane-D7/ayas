# Sprint 04: P0 Node IR, attributes, events and a11y node

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Core IR and a11y tree |
| **Sprint Goal** | `ayas-core` ships the concrete `Node` IR consumed by every renderer and the a11y tree builder with golden snapshots and the `SNAP` gate |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Core crate |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/architecture-review-01.md` section 5, PR 4; section 4.4, 4.10; D-02, D-08 |
| **Depends On** | Sprint 02 (`ayas-elements`), sprint 03 (`ayas-reactive`) |
| **Status** | ✅ Complete, commit 00f05d6 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

| Gate | Command |
| --- | --- |
| GATE | `cargo xtask ci` (FMT, CLIPPY, TEST, DEPS, SIZE, DENY, DOC, SCHEMA, SNAP) |
| FMT | `cargo fmt --all --check` |
| CLIPPY | `cargo clippy --workspace --all-targets -- -D warnings` |
| TEST | `cargo nextest run --workspace` and `cargo test --doc --workspace` |
| DEPS | `cargo xtask check-deps` |
| SIZE | `cargo xtask check-size` |
| DENY | `cargo deny check` |
| DOC | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` |
| SCHEMA | `cargo xtask gen-schema --check` |
| SNAP | `cargo insta test --check --workspace` |

Checkpoint artifact: `artifacts/m0/sprint-04.json`.

## Tickets

### S04-001: `Node` IR and element builder

| Field | Value |
| --- | --- |
| **Ticket ID** | S04-001 |
| **Title** | `Node`, `NodeData` (element, text, static, dynamic, fragment), `Element` builder, `Attr`, `AttrValue`, `Listener`, `Event`, `Key` |
| **Priority** | P0 |
| **Type** | Core API |
| **Estimated Effort** | M |
| **Source Finding** | Review 4.4 (concrete IR), 4.3 (`rsx` surface) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Node(Rc<NodeData>)` with `Clone`, `Debug`, `data()` and constructors `text`,
      `element`, `fragment`, `dynamic`, `static_node`.
- [x] `Element` builder: `attr`, `attr_text`, `bool_attr`, `listener`, `child`,
      `children`, `key`, `build`.
- [x] `Attr` (`text`, `empty`, `dynamic`), `AttrValue::resolve_text` (dynamic `None`
      omits the attribute), `Listener` with `Rc<dyn Fn(&Event)>`, `Event::kind`.
- [x] `Node` conversions from `&'static str`, `String` and `Cow<'static, str>`.
- [x] Dependencies only `ayas-elements` and `ayas-reactive`; no `cfg(target_os)` in
      the crate (check-deps).

### S04-002: Accessibility tree builder

| Field | Value |
| --- | --- |
| **Ticket ID** | S04-002 |
| **Title** | `A11yNode`, `A11yState`, `Toggle`, `build_a11y_tree` |
| **Priority** | P0 |
| **Type** | A11y |
| **Estimated Effort** | M |
| **Source Finding** | Review 4.10; D-08; finding F-11 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Role resolution: explicit `role` tokens first (validated through `ayas-elements`),
      then the element's implicit role rule; presentation/none splice children.
- [x] Accessible name order: `aria-label`, `alt`, text content (content roles or
      text-only children), `title`, `placeholder`; whitespace collapsed.
- [x] Value for form fields (`value` attribute, `textarea` content).
- [x] State: `disabled`, `required`, `checked`, `expanded`, `selected`, `pressed`,
      `level` (heading tag or `aria-level`), including `mixed`.
- [x] `aria-hidden="true"`, `hidden` and non-rendered tags (`script`, `style`, ...)
      are omitted; dynamic nodes and dynamic attribute closures are evaluated.

### S04-003: Snapshot tests and `SNAP` gate

| Field | Value |
| --- | --- |
| **Ticket ID** | S04-003 |
| **Title** | Insta snapshots for a11y trees; `cargo insta test --check --workspace` added to `cargo xtask ci` |
| **Priority** | P0 |
| **Type** | Tests / DevOps |
| **Estimated Effort** | S |
| **Source Finding** | Charter 9, 13 (gate 9); review 4.12 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `insta` dev-dependency with `default-features = false`; snapshots committed
      under `crates/ayas-core/tests/snapshots/`.
- [x] Snapshots: page structure, names/states/roles, presentation splicing.
- [x] `SNAP` gate runs in `cargo xtask ci`; `cargo-insta` 1.49.0 installed locally and
      in the CI workflow, documented in `CONTRIBUTING.md`.
- [x] `tests/node.rs` covers builders, dynamic attributes, listeners, fragments,
      static subtrees, clone sharing and Debug output.

### S04-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S04-004 |
| **Title** | Run the gate, commit `artifacts/m0/sprint-04.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m0/sprint-04.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `sprint-overview.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(core): Node IR, attrs, events, a11y node (p0)

- S04-001: Node IR, Element builder, attrs, listeners, keys
- S04-002: accessibility tree builder (roles, names, states)
- S04-003: insta snapshots and the SNAP gate
- S04-004: gate report artifacts/m0/sprint-04.json"
```
