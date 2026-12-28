# Sprint 53: P0 Island state persistence for HMR

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Persisted island state |
| **Sprint Goal** | Opt-in persisted signals in islands: on wasm the initial value comes from `sessionStorage` and every change is written back, so state survives the HMR full reload; native fallback and a test storage seam make the behaviour unit-testable |
| **Duration Estimate** | ~0.75 day |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M3.7.md`; PLAN-M3.5 HMR deferral |
| **Depends On** | Sprints 48, 51 (events), 32 (HMR reload) |
| **Status** | ✅ Complete, commit fa70212 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m37/sprint-53.json`.

## Tickets

### S53-001: `persisted_signal` API and storage seam

| Field | Value |
| --- | --- |
| **Ticket ID** | S53-001 |
| **Title** | `ayas_render_dom::persist::{StateStore, MemoryStore, persisted_signal_with, persisted_signal, clear_persisted_with}`: serde JSON, sessionStorage on wasm, effects own writes; tests |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | Opt-in state snapshot contract (PLAN-M3.5 deferral) |
| **Status** | ✅ Complete, commit fa70212 |

#### Acceptance Criteria

- [x] New `crates/ayas-render-dom/src/persist.rs` (<= 600 lines) with:
  - `pub trait StateStore { fn get(&self, key: &str) -> Option<String>; fn set(&self, key: &str, value: &str); fn remove(&self, key: &str); }`;
  - `MemoryStore` (`Rc<RefCell<HashMap<String, String>>>` or similar) for tests/native fallback;
  - `persisted_signal_with<T: Clone + Serialize + DeserializeOwned + 'static>(store: Rc<dyn StateStore>, storage_key: &str, default: T) -> Signal<T>`: reads `store.get`, parses JSON (missing/invalid/type-mismatch -> default and rewrite the stored value), creates a local `signal(initial)`, and registers an `effect` in the current fiber that serializes the current value on every change and writes `store.set` (initial write included, skipped when identical to avoid storage churn);
  - `clear_persisted_with(store, key)`;
  - wasm `SessionStore` (web-sys `SessionStorage` feature enabled) keyed with a stable prefix including the page path (e.g. `ayas:state:<pathname>:<key>`) so reloads of the same page restore and other pages do not collide; `persisted_signal<T>(key: &str, default: T) -> Signal<T>` wasm implementation using it; native implementation of `persisted_signal` returns a plain `signal(default)` (documented wasm-only persistence); `clear_persisted(key)` wasm removes the entry (native no-op).
- [x] Crate deps add `serde` (derive) + `serde_json` (licenses already allowed) and web-sys feature `Storage`; no new layer edges.
- [x] Export the API from `ayas_render_dom::persist` and through the facade `ayas::dom::{persisted_signal, clear_persisted}` (document `ayas::dom::persisted_signal` in docs; islands use it inside the island function before returning the node).
- [x] Tests `crates/ayas-render-dom/tests/persist.rs`: restore from stored JSON; set/update write back serialized values; invalid JSON resets to default and rewrites; missing key uses default; two keys independent; clear removes and next signal uses default; equality skip (no extra set when value unchanged? at least writes contain final value); native `persisted_signal` works.
- [x] Docs: module docs + `crates/ayas-mcp/docs/agent.md` or README note: opt-in, survives reloads/HMR within the tab (sessionStorage), cleared when the tab closes, never store secrets; quote storage prefix.

### S53-002: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S53-002 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m37/sprint-53.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.7.md) |
| **Status** | ✅ Complete, commit fa70212 |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m37/sprint-53.json` exits 0 on the VM (12 gates).
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.7.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(dom): opt-in persisted island signals for HMR reloads (p0)

- S53-001: persisted_signal with sessionStorage and test store seam
- S53-002: gate report artifacts/m37/sprint-53.json"
```
