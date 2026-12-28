# Sprint 45: P0 `ayas-fiber` core runtime and fiber tree

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Fiber runtime foundation |
| **Sprint Goal** | New `ayas-fiber` crate with an explicit `Runtime` instance (no thread-local globals), a fiber tree acting as owner scopes, local signals/memos/effects/batch/untrack with parity to `ayas-reactive`, recursive fiber dispose; existing `ayas-reactive` untouched |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M3.6.md` |
| **Depends On** | M3.5 complete |
| **Status** | ✅ Complete, commit e709995 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m36/sprint-45.json`.

## Tickets

### S45-001: `ayas-fiber` crate, explicit runtime graph

| Field | Value |
| --- | --- |
| **Ticket ID** | S45-001 |
| **Title** | New L1 crate `ayas-fiber` (`#![forbid(unsafe_code)]`, zero deps): `Runtime` instance owning nodes, dependency graph, observer stack, batching and flush; `Signal<T>`, `Memo<T>`, `Effect`, `untrack`, `batch` with the same semantics as `ayas-reactive` |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | PLAN-M3.6 |
| **Status** | ✅ Complete, commit e709995 |

#### Acceptance Criteria

- [x] `crates/ayas-fiber` added to workspace and `xtask/src/deps.rs` layer map as L1 with no dependencies; README and crate docs describe local state now and the global/shared layer and executors planned next.
- [x] API: `Runtime::new()`; `rt.signal(value) -> Signal<T>`; `Signal::{get, with, set, update}` (handles carry their runtime, Clone, not Copy; no thread-local state anywhere in the crate); `rt.memo(compute) -> Memo<T>` lazy recompute; `rt.effect(run) -> Effect` runs immediately and on dependency changes; `Effect::dispose(self)`; `rt.batch(|| ...)` coalesces effect runs; `ayas_fiber::untrack(|| ...)` (runtime-scoped or as method) skips tracking; `Memo::get` recompute only when dirty.
- [x] Two `Runtime` instances on one thread are fully isolated (same code, different values, no cross-notification): test with interleaved signals/effects.
- [x] Tests port the `ayas-reactive` semantics: dependency tracking, memo laziness/dirty propagation, effect coalescing in batch, untrack, dispose stops updates, panic guard keeps observer stack balanced (use `std::panic::catch_unwind` in tests), writes to different signals notify only their subscribers.

### S45-002: Fiber tree as owner scopes

| Field | Value |
| --- | --- |
| **Ticket ID** | S45-002 |
| **Title** | `Fiber` handles: parent/child tree, `fiber.with(|| ...)` sets the active fiber for state/effect creation, recursive `dispose` disposes owned nodes and child fibers, `Effect::dispose` removes subscriptions |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | PLAN-M3.6 |
| **Status** | ✅ Complete, commit e709995 |

#### Acceptance Criteria

- [x] `rt.fiber(None)` returns a root fiber; `rt.fiber(Some(&parent))` creates a child attached to the parent (child list tracked); `fiber.with(|| ...)` makes it the current owner for signals/memos/effects created inside (nested `with` restores the previous owner; guard is panic-safe).
- [x] `fiber.dispose()` recursively disposes the fiber, its children, all owned nodes and their dependency/subscription edges; signals/memos owned by it are gone; disposing twice is safe; effects owned by it no longer run on later signal writes; children disposed first or parent-first with idempotence documented and tested.
- [x] `Effect::dispose(self)` unsubscribes from signals/memos and stops future runs; dropping a `Signal` handle does not dispose the node (owned by fiber); a fiber created without a parent is independent.
- [x] Tests: child fiber state isolated from sibling; parent dispose kills children effects; signals created in a disposed fiber do not panic in unrelated fibers; owner stack restored after nested `with` and after a panic inside `with` (catch_unwind test); `Runtime` docs show a small component-like example.

### S45-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S45-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m36/sprint-45.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.6.md) |
| **Status** | ✅ Complete, commit e709995 |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m36/sprint-45.json` exits 0 on the VM (12 gates).
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.6.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(fiber): explicit reactive runtime and fiber tree (p0)

- S45-001: ayas-fiber crate with explicit Runtime, signals, memos, effects
- S45-002: fiber tree owner scopes with recursive dispose
- S45-003: gate report artifacts/m36/sprint-45.json"
```
