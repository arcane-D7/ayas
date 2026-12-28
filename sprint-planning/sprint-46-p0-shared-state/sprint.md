# Sprint 46: P0 Global shared state across threads

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Shared state and cross-thread wakeups |
| **Sprint Goal** | Add `Send + Sync` shared signals to `ayas-fiber`, bind them into a local runtime as graph nodes, coalesce external changes, and wake the owner runtime from any thread so effects run on the owner thread |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M3.6.md` |
| **Depends On** | Sprint 45 (`ayas-fiber`) |
| **Status** | ✅ Complete, commit d8cada9 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m36/sprint-46.json`.

## Tickets

### S46-001: `SharedSignal<T>` (`Send + Sync`, multi-thread writes)

| Field | Value |
| --- | --- |
| **Ticket ID** | S46-001 |
| **Title** | `ayas_fiber::global`: `SharedSignal<T>` backed by `Arc<RwLock<T>>` + version counter + watcher registry; `new`, `get`, `set`, `update`, `version`; Clone + Send + Sync; concurrent writers safe |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | PLAN-M3.6 global state |
| **Status** | ✅ Complete, commit d8cada9 |

#### Acceptance Criteria

- [x] New module `crates/ayas-fiber/src/global.rs` (keep `lib.rs` <= 600 lines: re-exports only in lib, implementation in global.rs) with `SharedSignal<T: Send + Sync + 'static>`: `SharedSignal::new(value)`, `get() -> T` (T: Clone), `with<R>(f)`, `set(value)`, `update(f)`, `version() -> u64`; `Send + Sync` static assertions in tests.
- [x] Values protected by `std::sync::RwLock` (poisoned lock handled without panics in lib; document strategy); writes bump a monotonic version; no `unsafe`; no thread-local state.
- [x] Tests: clone shared across 4 `std::thread`s doing concurrent `update` increments (final value equals sum, no lost updates), multiple threads `set` and read consistent values, version strictly increases per write, type is Send + Sync.

### S46-002: Bound signals, owner-thread effects and coalesced sync

| Field | Value |
| --- | --- |
| **Ticket ID** | S46-002 |
| **Title** | `rt.bind_shared(&shared) -> BoundSignal<T>` local graph node with `get`/`with`; `rt.sync_external()` applies external versions atomically and flushes effects once; disposed fibers stop receiving updates |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | PLAN-M3.6 local/global split |
| **Status** | ✅ Complete, commit d8cada9 |

#### Acceptance Criteria

- [x] `Runtime::bind_shared<T: Send + Sync>(&self, &SharedSignal<T>) -> BoundSignal<T>` creates an `External` node owned by the current fiber; `BoundSignal::{get, with, id}` read through the shared cell and track the local node like a local signal (memos/effects depending on it re-run when synced); `BoundSignal` is Clone, local (`!Send` is fine), not Copy.
- [x] `Runtime::sync_external() -> bool` checks the versions of the runtime's external nodes, marks only changed ones dirty (memo propagation + effect queueing like a write), flushes once in an implicit batch, clears the runtime's pending flag, and returns whether anything was flushed. Multiple writes to one or several shared signals before a sync produce one effect run per affected effect.
- [x] `SharedSignal` writes notify registered runtime inboxes (`Weak<Inbox>` style, no leak after runtime drop): the runtime inbox holds an `AtomicBool` pending flag plus an optional waker callback set via `Runtime::set_waker(Box<dyn Fn() + Send + Sync>)`; the waker is called once when pending flips false to true and is not called again for further writes until the runtime syncs.
- [x] Fiber dispose removes the external node from the graph and unregisters watchers (no reruns after dispose; weak watchers pruned); dropping a runtime leaves shared cells alive and does not panic.
- [x] Tests: bind + effect reading shared; write from a spawned thread; owner waits on an mpsc channel signalled by the waker, calls `sync_external`, effect runs on the owner thread (assert captured thread id) with the new value exactly once; two runtimes bound to the same shared signal both wake; two signals written from a thread before one sync -> effect runs once; dead effect/fiber no leak/no rerun; no-waker polling path works.

### S46-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S46-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m36/sprint-46.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.6.md) |
| **Status** | ✅ Complete, commit d8cada9 |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m36/sprint-46.json` exits 0 on the VM (12 gates).
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.6.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(fiber): shared multi-thread state and owner-thread effects (p0)

- S46-001: SharedSignal with version counter and watcher registry
- S46-002: BoundSignal, sync_external coalescing and waker wakeups
- S46-003: gate report artifacts/m36/sprint-46.json"
```
