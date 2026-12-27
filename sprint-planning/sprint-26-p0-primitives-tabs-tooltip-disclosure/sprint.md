# Sprint 26: P0 Primitives v0 (Tabs, Tooltip, Disclosure)

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | `ayas-primitives` Tabs, Tooltip, Disclosure |
| **Sprint Goal** | Complete `ayas-primitives` v0 with unstyled Tabs (roving selection), Tooltip (hover/focus + Escape) and Disclosure (toggle with aria-expanded), each with a11y-tree snapshots and behaviour tests |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Primitives |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` 6 FR-K1/K2, 5.5; `sprint-planning/PLAN-M2.md` |
| **Depends On** | Sprint 25 (`ayas-primitives` skeleton) |
| **Status** | ✅ Complete, commit eb8e508 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m2/sprint-26.json`.

## Tickets

### S26-001: Tabs

| Field | Value |
| --- | --- |
| **Ticket ID** | S26-001 |
| **Title** | `tabs::Tabs { selected: Signal<usize> }`: tab_list, tab(index, children), panel(index, children), handle_key(key, count) |
| **Priority** | P0 |
| **Type** | Primitives |
| **Estimated Effort** | M |
| **Source Finding** | FR-K1; PRD 5.5 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Tabs::new(selected)`, `selected()`, `select(index)`.
- [x] `tab_list(children)` = `<div role="tablist" aria-orientation="horizontal">`.
- [x] `tab(index, children)` = `<button type="button" role="tab" aria-selected=<dynamic selected==index> data-state=active|inactive tabindex=0|-1>` with click selecting the index.
- [x] `panel(index, children)` = `<div role="tabpanel" data-state=active|inactive hidden?>` rendered always, `hidden` when not selected (a11y tree excludes hidden panels).
- [x] `handle_key(key: &str, count: usize) -> bool`: ArrowRight/ArrowLeft move with wrapping, Home/End first/last, Enter/Space select (returns true); unknown keys false.

### S26-002: Tooltip

| Field | Value |
| --- | --- |
| **Ticket ID** | S26-002 |
| **Title** | `tooltip::Tooltip { open: Signal<bool> }`: trigger (hover/focus open, leave/blur close), content (`role="tooltip"`), Escape |
| **Priority** | P0 |
| **Type** | Primitives |
| **Estimated Effort** | S |
| **Source Finding** | FR-K1 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Tooltip::new(open)`, `is_open`, `set_open`, `open`, `close`, `handle_key` (Escape closes when open -> true).
- [x] `trigger(children)` = wrapper/button with `aria-describedby` omitted (no ids in v0) and listeners for `mouseenter`/`focus` opening and `mouseleave`/`blur` closing (use event kind names accepted by `ayas_core::Event`; verify what the DOM bridge supports and report).
- [x] `content(children)` dynamic: open => `<div role="tooltip" data-state="open">` children; closed => empty.
- [x] Tests simulate the stored listeners and Escape.

### S26-003: Disclosure

| Field | Value |
| --- | --- |
| **Ticket ID** | S26-003 |
| **Title** | `disclosure::Disclosure { open: Signal<bool> }`: trigger with aria-expanded, content region, toggle |
| **Priority** | P0 |
| **Type** | Primitives |
| **Estimated Effort** | S |
| **Source Finding** | FR-K1 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Disclosure::new(open)`, `is_open`, `set_open`, `toggle`, `handle_key` (Enter/Space toggle when focused semantics documented; returns true).
- [x] `trigger(children)`: `<button type="button" aria-expanded=<dynamic> data-state=open|closed>` with click listener toggling.
- [x] `content(children)`: dynamic, open => `<div role="region" data-state="open">` children; closed => empty.

### S26-004: Snapshots and behaviour tests

| Field | Value |
| --- | --- |
| **Ticket ID** | S26-004 |
| **Title** | Insta a11y-tree snapshots for Tabs (index 1 selected), Tooltip closed/open, Disclosure closed/open; behaviour tests |
| **Priority** | P0 |
| **Type** | Tests |
| **Effective Effort** | S |
| **Source Finding** | M2 exit criterion |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] New snapshots committed under `crates/ayas-primitives/tests/snapshots/`; `cargo insta test --check -p ayas-primitives` passes.
- [x] Behaviour tests: tab click changes selection and panel visibility (hidden toggles), handle_key wrapping; tooltip open/close listeners and Escape; disclosure toggle + content appearance.

### S26-005: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S26-005 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m2/sprint-26.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M2.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m2/sprint-26.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M2.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(primitives): Tabs, Tooltip and Disclosure (p0)

- S26-001: Tabs
- S26-002: Tooltip
- S26-003: Disclosure
- S26-004: a11y snapshots and behaviour tests
- S26-005: gate report artifacts/m2/sprint-26.json"
```
