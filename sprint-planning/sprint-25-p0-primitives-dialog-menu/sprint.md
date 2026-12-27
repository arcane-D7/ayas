# Sprint 25: P0 Primitives v0 (Dialog + Menu)

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | `ayas-primitives` Dialog and Menu |
| **Sprint Goal** | New L1 crate `ayas-primitives` with unstyled, headless Dialog and Menu contracts (ARIA/data-state wiring + signal state), a11y-tree snapshots and behaviour tests; facade re-exports `primitives` |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Primitives |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` 6 FR-K1/K2, 5.5; `sprint-planning/PLAN-M2.md` |
| **Depends On** | Sprint 13 (island/props patterns), M0 core/reactive/elements |
| **Status** | ✅ Complete, commit 19038c8 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m2/sprint-25.json`.

## Tickets

### S25-001: `ayas-primitives` crate skeleton + Dialog

| Field | Value |
| --- | --- |
| **Ticket ID** | S25-001 |
| **Title** | `ayas-primitives` (L1: core, elements, reactive, macros) with `dialog::Dialog` (open Signal, root/trigger/content/close_button, handle_key) |
| **Priority** | P0 |
| **Type** | Primitives |
| **Estimated Effort** | M |
| **Source Finding** | FR-K1/K2; PRD 5.5 contract naming |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Crate `crates/ayas-primitives` (forbid unsafe, docs on public items, README); `xtask/src/deps.rs` allows the reviewed same-layer edge `("ayas-primitives", "ayas-macros")` with a comment; `cargo xtask check-deps` passes.
- [x] `pub mod dialog`: `pub struct Dialog` built from `Signal<bool>` (`new`, `is_open`, `set_open`, `open`, `close`, `handle_key(&self, key: &str) -> bool` where Escape closes when open).
- [x] `trigger(children)` renders `<button type="button" aria-haspopup="dialog" aria-expanded=<open> data-state=open|closed>` with a click listener opening the dialog (no CSS attributes).
- [x] `content(children)` renders (only while open) `<div role="dialog" aria-modal="true" data-state="open">` wrapping the children; closed renders no element.
- [x] `close_button(children)` renders a button that closes the dialog; `root(children)` wraps with `data-state`.
- [x] Facade `pub use ayas_primitives as primitives;` under `ssr` (and usable in islands via default deps? keep root export unconditional if no ssr-only deps) and dependency added.

### S25-002: Menu

| Field | Value |
| --- | --- |
| **Ticket ID** | S25-002 |
| **Title** | `menu::Menu` (`open: Signal<bool>`): trigger (`aria-haspopup="menu"`, expanded), content (`role="menu"`), item (`role="menuitem"`, calls callback and closes), `handle_key` |
| **Priority** | P0 |
| **Type** | Primitives |
| **Estimated Effort** | M |
| **Source Finding** | FR-K1 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Menu::new(open)` with `is_open`, `set_open`, `open`, `close`, `handle_key` (Escape closes and returns true; ArrowDown/ArrowUp/Enter/Space return true as handled placeholders while open or false closed, documented).
- [x] `trigger(children)`: `<button type="button" aria-haspopup="menu" aria-expanded=<open> data-state=open|closed>` with click listener toggling open.
- [x] `content(children)`: while open `<div role="menu" data-state="open">`; closed renders nothing.
- [x] `item(children, on_select: impl Fn() + 'static)`: `<div role="menuitem" tabindex="-1" data-state="open"?>` with click listener invoking `on_select` then closing the menu; unstyled.
- [x] Behaviour test: clicking the trigger opens the menu; clicking an item fires the callback once and closes it (invoke the stored EventListener from the Node tree, no browser needed).

### S25-003: A11y snapshots and behaviour tests

| Field | Value |
| --- | --- |
| **Ticket ID** | S25-003 |
| **Title** | `crates/ayas-primitives/tests/a11y.rs` with `ayas_core::a11y::build_a11y_tree` insta snapshots for Dialog and Menu (closed/open) and keyboard/click behaviour |
| **Priority** | P0 |
| **Type** | Tests |
| **Effective Effort** | S |
| **Source Finding** | M2 exit criterion (unstyled primitives pass a11y-tree tests) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Snapshots committed under `crates/ayas-primitives/tests/snapshots/`: dialog closed (only trigger button with expanded false), dialog open (button expanded true + dialog role with text), menu closed, menu open (menu role + two menuitems).
- [x] `cargo insta test --check -p ayas-primitives` (or the workspace equivalent) passes with the committed snapshots.
- [x] Tests cover Escape closing, trigger click opening, item click closing + callback, close_button click.

### S25-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S25-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m2/sprint-25.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M2.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m2/sprint-25.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M2.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(primitives): Dialog and Menu (p0)

- S25-001: ayas-primitives crate + Dialog
- S25-002: Menu
- S25-003: a11y snapshots and behaviour tests
- S25-004: gate report artifacts/m2/sprint-25.json"
```
