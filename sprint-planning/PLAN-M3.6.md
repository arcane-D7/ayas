# PLAN-M3.6: Reactive fibers, shared state and web executor

Status: active (started 2026-12-28). Scope: build the global reactive runtime that M4
and the web renderer need, before M4 native begins.

## Why now

The M0 reactive runtime (`ayas-reactive`) is a thread-local graph of `Rc` nodes with
`Copy` signal ids; `ayas-render-dom` binds one effect per `<ayas-slot>` and clears and
rebuilds the slot subtree on every change. `ayas-fiber` gives Ayas:

- a global runtime that owns a **fiber tree** (component/scope instances with local
  state, child fibers, cleanup and lifecycle), independent instances for tests/SSR;
- **local state** (per fiber, single-thread fast path) and **global shared state**
  (`Send + Sync` values usable across Rust threads, with effects scheduled back on the
  owner thread);
- an **executor abstraction**: current-thread/native pool for Rust threads and a
  wasm-compatible web adapter (microtask/frame batched, DOM effects on the main
  thread). WebAssembly threads (SharedArrayBuffer + cross-origin isolation) are an
  opt-in future executor, never a requirement for the default web build;
- fine-grained DOM bindings on top of fibers (text/attr/class effects with equality
  guards, scoped blocks, keyed lists, listener cleanup, hydration adoption) so an
  update touches the minimum possible DOM.

True multi-thread work happens in the runtime/state graph; DOM access stays on the
thread that owns the document. The web adapter batches commits per microtask/frame and
can use worker threads only for pure computation when isolation allows it.

## Rules

- One sprint = one commit (`feat(...)` or `fix(...)`) plus docs commit
  `docs(sprint-NN): record completion hash`, push to `main`.
- Every sprint closes with `cargo xtask ci --report artifacts/m36/sprint-NN.json` green
  (12 gates). A gate that cannot run is FAIL, never SKIP.
- 100% of tickets per sprint; orchestrator writes tickets, dispatches one writer
  subagent, reviews, runs the full gate and commits.
- English only in repo text; no em/en dash; files <= 600 lines; `#![forbid(unsafe_code)]`
  in new crates; tests for every behaviour change.
- Existing `ayas-reactive` public API stays working; migration of DOM is incremental
  and the CLI gate (hello/blog/todo templates) must stay green at every sprint.

## Sprints

| Sprint | Name | Type | Exit evidence | Status |
| --- | --- | --- | --- | --- |
| 45 | `ayas-fiber` core runtime and fiber tree | feat | independent `Runtime` instances, fibers as owner scopes with recursive dispose, local signals/memos/effects/batch parity, tests; `ayas-reactive` unchanged | ✅ Complete, commit e709995 |
| 46 | Global shared state across threads | feat | `Send + Sync` shared signals/store, cross-thread writes with effects scheduled on the owner thread, batch coalescing, thread tests | ✅ Complete, commit d8cada9 |
| 47 | Scheduler, executors and web adapter | feat | executor trait, current-thread + native pool executors, wasm microtask/frame executor in `ayas-render-dom`, phase-ordered commits, wakeups from shared state | ✅ Complete, commit a907ee0 |
| 48 | Fine-grained DOM bindings on fibers | feat | text/attr/class bindings with equality guards, scoped block mount/dispose, listener cleanup, hydration adoption of existing nodes; operation counters in tests | ✅ Complete, commit a340a0a |
| 49 | Keyed lists, event batching and commit proof | feat | keyed list reconciliation moves existing nodes, automatic batch per event handler, DOM op counter tests prove minimal writes and gate template checks stay green | ✅ Complete, commit 0cef973 |
| 50 | M3.6 close | docs | ADR + docs/README, measured DOM op counts, all reports green, plan complete | ✅ Complete, commit 414c580 |

## Exit criterion

`artifacts/m36/sprint-45.json` to `sprint-50.json` green; a real island update is
driven by fibers with fine-grained DOM operations (no slot subtree rebuild for
text/attr updates, keyed list reorder moves nodes); shared state works across Rust
threads; the web adapter batches commits without requiring wasm threads.

## Out of scope (later)

- PPR async data holes (M4 renderer work).
- State-preserving island HMR snapshot contract.
- Web worker compute offload behind `crossOriginIsolated` (design leaves an executor
  seam; implementation later).
- Native rendering backends (`ayas-scene`/`ayas-gpu`/`ayas-desktop`).
