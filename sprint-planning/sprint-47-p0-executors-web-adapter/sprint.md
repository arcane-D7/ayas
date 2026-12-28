# Sprint 47: P0 Scheduler, executors and web adapter

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Execution model |
| **Sprint Goal** | Runtime scheduling via an `Executor` trait (immediate default, queued/deferred for batching), native `ThreadPool` for Send compute jobs, and a wasm web executor adapter in `ayas-render-dom` (microtask batched, main-thread DOM) with a Send waker bridge |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M3.6.md` |
| **Depends On** | Sprints 45, 46 |
| **Status** | ✅ Complete, commit a907ee0 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m36/sprint-47.json`.

## Tickets

### S47-001: `Executor` trait, immediate and queued executors, deferred flush

| Field | Value |
| --- | --- |
| **Ticket ID** | S47-001 |
| **Title** | `ayas_fiber::executor`: `Executor::schedule(Box<dyn FnOnce()>)`, `ImmediateExecutor` (default), `QueueExecutor` (deterministic drain), `Runtime::with_executor(Rc<dyn Executor>)` and coalesced deferred flush |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | PLAN-M3.6 executors |
| **Status** | ✅ Complete, commit a907ee0 |

#### Acceptance Criteria

- [x] New module `crates/ayas-fiber/src/executor.rs` (keep lib.rs <= 600 lines; split runtime internals into a module if needed): `pub trait Executor { fn schedule(&self, task: Box<dyn FnOnce()>); }` documented as owner-thread execution (tasks capture `!Send` runtime state; never moved across threads by the trait itself).
- [x] `ImmediateExecutor` runs the task synchronously (default `Runtime::new()` keeps current synchronous semantics and all existing tests); `QueueExecutor` (`Rc`, `new()`, `run_pending() -> usize`, `is_empty()`) queues tasks FIFO for deterministic tests/web/native owner loops.
- [x] `Runtime::with_executor(Rc<dyn Executor>)` (or `set_executor`): signal writes propagate dirty marks immediately but effect flushing is scheduled once per pending batch (a `AtomicBool`/Cell flag coalesces writes and batched commits until the executor runs the flush); initial effect creation still runs synchronously; `sync_external` schedules the flush when deferred and still returns whether anything changed; `Runtime::flush_now()` runs pending effects immediately for tests/tools.
- [x] Tests `crates/ayas-fiber/tests/executor.rs`: deferred runtime with QueueExecutor: two signal writes -> zero effect runs before drain, effect runs once after `run_pending`; two effects each once; a write inside an effect schedules another drain (not infinite loop); `flush_now` works; immediate runtime unchanged (existing tests green).

### S47-002: Native `ThreadPool` for Send compute and waker bridge

| Field | Value |
| --- | --- |
| **Ticket ID** | S47-002 |
| **Title** | `ayas_fiber::pool::ThreadPool` (std threads, fixed workers) for `Send` compute jobs; integration test: worker updates `SharedSignal`, waker wakes owner runtime, effects run on owner thread |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | PLAN-M3.6 multi-thread Rust capability |
| **Status** | ✅ Complete, commit a907ee0 |

#### Acceptance Criteria

- [x] `ThreadPool::new(workers: usize)` (>=1, clamp), `spawn<F: FnOnce() + Send + 'static>(&self, job: F)`, `len()`, graceful `Drop` (close channel, join workers); poisoned locks handled without panics; no unsafe; works on native (cfg(not(target_arch = "wasm32"))) with a documented stub/unavailable error on wasm? The crate builds for wasm in the WASM gate only for crates that target wasm: check whether ayas-fiber is compiled for wasm32; if yes make pool compile on wasm with threads disabled returning an error or cfg-gate the module while keeping API docs. Simplest: compile module everywhere using std::thread (std::thread::spawn compiles on wasm32-unknown-unknown but panics at runtime); document native-only and keep it compiling.
- [x] Tests `crates/ayas-fiber/tests/pool.rs`: 8 jobs on 2 workers all complete and results collected via mpsc; drop joins cleanly; pool + SharedSignal + Runtime: worker task increments shared signal, waker sends to owner channel, owner calls sync_external, effect observes the final value on the owner thread (capture ThreadId) once.
- [x] Docs in crate README explain local runtime vs shared state vs executors (owner thread effects, compute on pool, web main thread).

### S47-003: Web wasm executor adapter in `ayas-render-dom`

| Field | Value |
| --- | --- |
| **Ticket ID** | S47-003 |
| **Title** | `ayas_render_dom::executor::WebExecutor` implementing `ayas_fiber::Executor`: microtask scheduling on wasm32 via `wasm_bindgen_futures::spawn_local`, immediate fallback on native; `ayas-render-dom` depends on `ayas-fiber` (L2 -> L1) |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | PLAN-M3.6 web adapter |
| **Status** | ✅ Complete, commit a907ee0 |

#### Acceptance Criteria

- [x] `crates/ayas-render-dom/src/executor.rs`: `pub struct WebExecutor` (`Clone` via Rc/empty struct; `Default`) implementing `ayas_fiber::Executor`; on `target_arch = "wasm32"` uses `wasm_bindgen_futures::spawn_local(async move { task(); })` so the browser runs the task as a microtask on the main thread (keeps DOM access on the document thread); on native targets runs the task immediately (documented, allows unit tests and non-wasm builds). Optional `request_frame` helper only if trivial; do not add worker/SharedArrayBuffer code (out of scope, documented as future executor).
- [x] `ayas-render-dom/Cargo.toml` adds `ayas-fiber` (path, L1; verify xtask DEPS gate accepts L2 -> L1) and lib.rs exports the module; docs explain microtask batching, main-thread DOM rule, and that wasm threads need cross-origin isolation and are not required for the default build.
- [x] Test `crates/ayas-render-dom/tests/executor.rs` (native): WebExecutor runs scheduled tasks, works as Runtime executor with deferred coalescing (write two signals, one effect run after executor drain in the native fallback? native WebExecutor executes immediately so schedule runs; test with a custom counting executor for deferral and WebExecutor for direct execution); wasm compile validated by the full gate WASM gate.

### S47-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S47-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m36/sprint-47.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.6.md) |
| **Status** | ✅ Complete, commit a907ee0 |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m36/sprint-47.json` exits 0 on the VM (12 gates).
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.6.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(fiber): executors, native thread pool and web adapter (p0)

- S47-001: Executor trait, queued deferred flush
- S47-002: native ThreadPool and shared state wakeup integration
- S47-003: WebExecutor wasm microtask adapter in ayas-render-dom
- S47-004: gate report artifacts/m36/sprint-47.json"
```
