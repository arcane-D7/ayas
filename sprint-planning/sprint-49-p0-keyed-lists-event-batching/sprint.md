# Sprint 49: P0 Keyed lists, event batching and commit proof

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Minimal DOM commits |
| **Sprint Goal** | Keyed list reconciliation patches existing DOM nodes in place (create only new keys, remove only missing keys, move existing nodes), event handlers run in one runtime batch, and counting-DOM tests plus the todo template prove minimal DOM operations |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M3.6.md` |
| **Depends On** | Sprint 48 |
| **Status** | ✅ Complete, commit 0cef973 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m36/sprint-49.json`.

## Tickets

### S49-001: Keyed children reconciliation and DOM move primitives

| Field | Value |
| --- | --- |
| **Ticket ID** | S49-001 |
| **Title** | `Node` key convention (`data-ay-key`, builder `key()`), `Dom::{remove_child, insert_before}`, in-place element patching with keyed child reconciliation (create/remove/move/update minimal) |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | PLAN-M3.6 keyed lists |
| **Status** | ✅ Complete, commit 0cef973 |

#### Acceptance Criteria

- [x] `ayas-core`: element builder gains `key(key: impl Into<String>)` setting attribute `data-ay-key`; docs describe it as the stable identity hint for keyed lists (SSR renders it as a normal attribute; no NodeData change needed).
- [x] `ayas-render-dom::Dom` gains `remove_child(parent, child)` and `insert_before(parent, child, reference)` (required methods); `WebDom` implements them with web-sys; all test DOMs in the repo implement them.
- [x] Binder patch path for a rebuilt dynamic slot/element: if the new Node is an Element with the same tag as the existing single element child, patch that DOM element in place instead of clearing:
  - attrs: compare computed values with current DOM via `get_attr`, set only changed/added and remove only removed (equality guard);
  - listeners: replace handlers on the existing element (`remove_listeners` then attach new);
  - children: reconcile in order. Keyed children are identified by the `data-ay-key` attr on the Node/DOM element. Build old key->DOM node map; for each new keyed child in order reuse the existing DOM node (patch it recursively), move it with `insert_before` only when its position differs; create nodes only for new keys; remove DOM nodes only for keys no longer present (calling recursive remove_listeners and disposing old child fibers). Unkeyed children fall back to same-tag/text positional patching, or full rebuild when shapes are incompatible.
  - Teardown of removed nodes disposes their fibers; patched nodes reuse their fiber or get fresh bound effects without leaking old ones.
- [x] Text nodes in keyed/unkeyed children update via `set_text` only when changed; no element recreation for unchanged keys. Code lives in `binder.rs` (split into `binder/` modules if needed, all files <= 600 lines).

### S49-002: Automatic batch per event handler

| Field | Value |
| --- | --- |
| **Ticket ID** | S49-002 |
| **Title** | Listener attachment wraps handler calls in `thread_runtime().batch(|| ...)` so multiple signal writes in one click flush effects once; tests with a mock that fires handlers |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | S |
| **Source Finding** | PLAN-M3.6 event batching |
| **Status** | ✅ Complete, commit 0cef973 |

#### Acceptance Criteria

- [x] Every listener attached by the binder (initial hydration and patched/created nodes) runs `handler(&Event)` inside a runtime batch; errors/panics still propagate after the batch depth guard drops (guard-based).
- [x] Test in `crates/ayas-render-dom/tests/bindings.rs`: a handler sets two signals read by one effect; triggering the captured handler once runs the effect exactly once with both new values; a handler with no writes runs the effect zero times; nested listener batch + manual batch composes.
- [x] No public API break: `Dom::add_listener` signature unchanged.

### S49-003: Counting-DOM keyed proof, todo template and gate

| Field | Value |
| --- | --- |
| **Ticket ID** | S49-003 |
| **Title** | CountingDom tests prove minimal operations for keyed insert/remove/move/update; todo template uses `key(id)`; full gate + browser verification of todo/blog hydration |
| **Priority** | P0 |
| **Type** | Tests / CLI |
| **Effective Effort** | M |
| **Source Finding** | PLAN-M3.6 exit criterion (minimal DOM ops) |
| **Status** | ✅ Complete, commit 0cef973 |

#### Acceptance Criteria

- [x] CountingDom gains operation counters for `insert_before`/`remove_child`/listener add/remove and a child-order inspector. Tests: list [A,B,C] -> [C,A,D]: create_element calls 0 for A/C, 1 for D (list item element), remove_child 1 (B), insert_before moves the existing C/A nodes (no recreation); update A title -> set_text only for A (1 op); unchanged list recompute -> 0 structural DOM writes (`create_element`/`create_text`/`set_text`/`set_attr`/`remove_attr`/`clear`/`remove_child`/`insert_before`); listener refresh is allowed and not counted as a structural write.
- [x] Todo template island `li` carries `.key(id.to_string())` (keep `data-todo-id`); template snapshot/CLI checks still pass; todo add/toggle/remove works in the gate and is verified in a real browser (orchestrator does the browser pass after the sprint).
- [x] Full `cargo xtask ci --report /tmp/sprint-49-retry.json` passes (12 gates: SIZE, WASM, CLI included); `cli_smoke.rs` stays <= 600 lines.
- [x] New tests live in `crates/ayas-render-dom/tests/bindings.rs` or a new `tests/keyed.rs`, files <= 600 lines.

### S49-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S49-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m36/sprint-49.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.6.md) |
| **Status** | ✅ Complete, commit 0cef973 |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m36/sprint-49.json` exits 0 on the VM (12 gates).
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.6.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(dom): keyed reconciliation, event batching and DOM op proof (p0)

- S49-001: keyed children reconciliation and DOM move primitives
- S49-002: automatic batch per event handler
- S49-003: counting-DOM proof and todo keyed list
- S49-004: gate report artifacts/m36/sprint-49.json"
```
