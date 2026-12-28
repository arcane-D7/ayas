# Sprint 48: P0 DOM hydration on fibers with fine-grained bindings

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Reactive shim and fiber hydration |
| **Sprint Goal** | `ayas-reactive` runs on an `ayas-fiber` thread runtime (same public API, compatibility shim); every island hydrates inside a fiber; dynamic text updates with `set_text`, attributes skip equal writes, rebuilt subtrees bind nested dynamics with child fibers and clean listeners/effects |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M3.6.md` |
| **Depends On** | Sprints 45-47 |
| **Status** | ✅ Complete, commit a340a0a |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m36/sprint-48.json`.

## Tickets

### S48-001: `ayas-fiber` thread default runtime and low-level graph bridge

| Field | Value |
| --- | --- |
| **Ticket ID** | S48-001 |
| **Title** | Split `ayas-fiber` internals into modules (lib stays <= 600), add `thread_runtime()` default runtime plus documented low-level node operations for the `ayas-reactive` compatibility shim |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | PLAN-M3.6 migration path |
| **Status** | ✅ Complete, commit a340a0a |

#### Acceptance Criteria

- [x] `ayas-fiber/src/lib.rs` (599 lines) is split into modules (`runtime.rs`, `node.rs`, handles as needed) keeping the public API and all tests unchanged; new code never pushes a file past 600 lines.
- [x] `ayas_fiber::thread_runtime() -> Runtime` creates one default runtime per thread on demand (the single documented thread-local in the crate; explicit `Runtime::new()` stays isolated). `Runtime::current_fiber() -> Option<Fiber>` (or equivalent) is available inside an active fiber scope.
- [x] Low-level graph bridge used by `ayas-reactive` (documented `#[doc(hidden)]` or public `bridge` module): create source cell node, read source cell, notify node; create/read memo cell, take dirty; create effect node from `Rc<dyn Fn()>`, evaluate observer, track, run effect, dispose node; batch depth handling; `untrack`; fiber current/create/enter/with/dispose. Keep it small and covered by the existing runtime tests plus two-runtimes isolation.
- [x] Tests: `thread_runtime()` returns the same runtime within a thread; a `signal`/`memo`/`effect` smoke test through the bridge; explicit runtime isolation still holds.

### S48-002: `ayas-reactive` compatibility shim on `ayas-fiber`

| Field | Value |
| --- | --- |
| **Ticket ID** | S48-002 |
| **Title** | Rewrite `ayas-reactive` internals to delegate to `ayas_fiber::thread_runtime()` (Copy handles preserved, same API/semantics), add dependency edge `ayas-reactive -> ayas-fiber` |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | Same runtime for templates and DOM bindings |
| **Status** | ✅ Complete, commit a340a0a |

#### Acceptance Criteria

- [x] `ayas-reactive` depends on `ayas-fiber` (path; same-layer L1 edge added to the xtask DEPS allowlist); its `runtime.rs` no longer owns a separate graph but wraps the thread default runtime graph through the bridge; `Signal<T>` stays `Copy`, `memo`, `effect`, `Owner`, `Effect::dispose`, `batch`, `untrack` keep identical semantics and public docs.
- [x] `Owner` maps to a child fiber on the thread default runtime (`Owner::new`, `with`, `dispose`); `ayas_reactive::effect` creates effects owned by the current fiber; disposing a fiber/owner kills its effects.
- [x] All existing `ayas-reactive`, `ayas` and `ayas-render-dom` tests pass unchanged (behaviour parity), plus a test proving an `ayas-fiber` fiber `with` scope owns signals created through `ayas_reactive::signal` (owner interop) and that disposing the fiber stops an `ayas_reactive::effect`.
- [x] No stray thread-locals in `ayas-reactive`; crate docs mention the fiber runtime underneath.

### S48-003: Fiber island hydration, nested bindings, guards and cleanup

| Field | Value |
| --- | --- |
| **Ticket ID** | S48-003 |
| **Title** | `hydrate_island` builds an island inside a fiber; hydration uses fine bindings: attr equality guard, dynamic text via `set_text`, rebuilt subtrees bind nested dynamics with child fibers, old fibers disposed and listeners removed; macro emits the new entry, `Dom::remove_listeners` added |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | PLAN-M3.6 fine-grained DOM |
| **Status** | ✅ Complete, commit a340a0a |

#### Acceptance Criteria

- [x] `ayas-render-dom` exports `hydrate_island` (wasm: `hydrate_island(&Element, impl FnOnce() -> Node)`) which creates a fiber in the thread default runtime, runs the island build closure and hydration inside `fiber.with`, so island signals are owned by that fiber; `hydrate_root` keeps working for existing tests by creating a fiber internally.
- [x] Macro `#[island]` hydrate codegen (wasm branch) calls `::ayas::dom::hydrate_island(&__ayas_root, || { props decode; island node })`; `ayas::dom` facade re-exports it; SSR branch unchanged; blog/todo islands still hydrate in the browser gate.
- [x] Attribute bindings keep a last-value cell and skip `set_attr`/`remove_attr` when the computed value (`Option<String>`) is unchanged; test with a counting mock Dom (equal recompute -> 0 ops, toggle -> 1 op).
- [x] Dynamic slot fast path: when the computed node is a single `Text`, reuse the existing single text child and call `set_text` (0 create/clear ops); test counting mock Dom.
- [x] Rebuilt subtrees (non-text dynamic) are created with `append_bound` inside a child fiber so nested `Dynamic`/attrs/listeners stay reactive; before clearing, the previous child fiber is disposed and `remove_listeners` is called recursively on old nodes. `Dom` trait gains `fn remove_listeners(&self, _node: &Self::Node) {}` (default no-op); `WebDom` stores closures with their node and removes them via `is_same_node`; tests prove nested dynamic updates after a parent slot rebuild and that teardown disposes old effects/listeners (counting mock).
- [x] `crates/ayas-render-dom/src/hydrate.rs` and `web.rs` stay <= 600 lines (split `binder.rs` if needed); full `cargo xtask ci --report /tmp/sprint-48-retry.json` passes including WASM and the CLI dev template checks; no browser regression expected.

### S48-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S48-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m36/sprint-48.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.6.md) |
| **Status** | ✅ Complete, commit a340a0a |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m36/sprint-48.json` exits 0 on the VM (12 gates).
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.6.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(dom): fiber-owned hydration with fine bindings and cleanup (p0)

- S48-001: ayas-fiber thread runtime and graph bridge
- S48-002: ayas-reactive shim on ayas-fiber
- S48-003: hydrate_island, attr/text guards, nested binding and listener cleanup
- S48-004: gate report artifacts/m36/sprint-48.json"
```
