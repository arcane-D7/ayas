# Sprint 03: P0 Reactive signals, memos, effects and scopes

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Reactive core |
| **Sprint Goal** | `ayas-reactive` provides `Copy` signals, lazy memos, effects, batches, `untrack` and owner scopes on a dependency-tracking runtime with no dependencies |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Core runtime |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/architecture-review-01.md` section 5, PR 3; section 4.1, 4.4; D-18 |
| **Depends On** | Sprint 02 (workspace lints and crate conventions) |
| **Status** | ✅ Complete, commit 308d1de |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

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

Checkpoint artifact: `artifacts/m0/sprint-03.json`.

## Tickets

### S03-001: Thread-local runtime and dependency graph

| Field | Value |
| --- | --- |
| **Ticket ID** | S03-001 |
| **Title** | Node graph with tracking, dirty propagation, effect queue, observer guards and scope disposal |
| **Priority** | P0 |
| **Type** | Core runtime |
| **Estimated Effort** | M |
| **Source Finding** | Review 4.4 (Dynamic is the only reactive point) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Signal`, `Memo` and `Effect` nodes live in a thread-local runtime; nodes are owned by the active `Owner` scope.
- [x] Dependency tracking records observer reads and removes stale edges when a memo or effect reruns.
- [x] Writes mark downstream memos dirty (transitively) and queue effects once; effects flush at the end of a write or batch.
- [x] `batch` defers effect runs to the outermost end; `untrack` suspends dependency tracking; panics in a closure restore the observer stack and batch depth.
- [x] Disposing a scope frees its nodes recursively and removes dependency edges.

### S03-002: `Signal`, `Memo`, `effect`, `Owner` handles

| Field | Value |
| --- | --- |
| **Ticket ID** | S03-002 |
| **Title** | Public API: `Copy` `Signal<T>` and `Memo<T>`, `effect`, `Owner`, `batch`, `untrack` |
| **Priority** | P0 |
| **Type** | Core API |
| **Estimated Effort** | M |
| **Source Finding** | Review 4.3 (`get`/`set`/`update` surface); PRD section 5.3 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `signal(value) -> Signal<T>` with `get`, `set`, `update`, `with`; `Signal<T>: Copy`.
- [x] `memo(compute) -> Memo<T>` computes once eagerly, recomputes lazily after a dependency change and caches the value; `Memo<T>: Copy`.
- [x] `effect(run) -> Effect` runs immediately, reruns on dependency changes and stops after `dispose`.
- [x] `Owner::new`, `Owner::with`, `Owner::dispose` with parent/child scopes; `Default` implemented.
- [x] No dependencies; `#![forbid(unsafe_code)]`; workspace lints pass (`missing_docs`, no `unwrap`/`expect` in library code).
- [x] Crate README and runnable crate docs example (doctest).

### S03-003: Reactive behaviour tests

| Field | Value |
| --- | --- |
| **Ticket ID** | S03-003 |
| **Title** | Integration tests: lazy memos, diamond dedupe, conditional effects, batches, untrack, disposal |
| **Priority** | P0 |
| **Type** | Tests |
| **Estimated Effort** | S |
| **Source Finding** | Charter 9 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Tests cover read/write/update, `Copy` handles, lazy memo recompute, memo chains, conditional effect dependencies, batch coalescing, `untrack`, and owner disposal (including child scopes).
- [x] Runtime unit tests cover recursive scope disposal and observer stack balance after a panic.

### S03-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S03-004 |
| **Title** | Run the gate, commit `artifacts/m0/sprint-03.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m0/sprint-03.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `sprint-overview.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(reactive): signals, scopes, memos (p0)

- S03-001: thread-local runtime, dependency tracking, scope disposal
- S03-002: Copy Signal and Memo, effect, Owner, batch, untrack
- S03-003: reactive behaviour and runtime tests
- S03-004: gate report artifacts/m0/sprint-03.json"
```
