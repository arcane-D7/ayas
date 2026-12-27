# Sprint 15: P0 Server functions, request body and request cache

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Server functions and request cache |
| **Sprint Goal** | `#[server]` generates `POST /__ayas/fn/<name>` JSON endpoints plus wasm client stubs (fetch), `RequestContext` exposes the body and a per-request memo cache, and the app generator registers server functions |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Server / Macros |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/PRD.md` 7.3, FR-S1; D-05; `PLAN-M1.md` |
| **Depends On** | Sprint 11 (route codegen), sprint 14 (wasm islands) |
| **Status** | ✅ Complete, commit bfbe862 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m1/sprint-15.json`.

## Tickets

### S15-001: Request body and per-request cache

| Field | Value |
| --- | --- |
| **Ticket ID** | S15-001 |
| **Title** | `RequestContext::{body_bytes, body_str, memoize}`, server collects the body up to `body_limit` (default 1 MB) |
| **Priority** | P0 |
| **Type** | Server |
| **Estimated Effort** | S |
| **Source Finding** | PRD 7.3 (body limit), 7.4 (request memo layer) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `dispatch` reads the request body with `axum::body::to_bytes` using `inner.body_limit.unwrap_or(1 << 20)`; larger bodies return 413.
- [x] `RequestContext` carries the body bytes and a shared `Arc<Mutex<HashMap<...>>>` cache; `memoize(key, compute)` computes once per request and clones the value.
- [x] Manual `Debug` (no cache internals); server test covers a POST body echo and memoized page rendering (`41 41`).

### S15-002: `#[server]` macro and wasm client stubs

| Field | Value |
| --- | --- |
| **Ticket ID** | S15-002 |
| **Title** | `#[server]` expansion: private impl, host wrapper, JSON handler, wasm32 async client stub; `ayas_render_dom::{fetch_text, spawn, ServerError}` |
| **Priority** | P0 |
| **Type** | Macros / Client |
| **Estimated Effort** | M |
| **Source Finding** | PRD 7.3, FR-S1; D-05 (JSON) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Macro validates sync function, no generics/self/non-ident params, return `Result<T, ServerError>`.
- [x] Host: `fn name` wrapper calls the private impl; `pub fn __ayas_server_handler_<name>(&RequestContext)` parses arguments with serde, returns JSON `T` (200) or `{"error": message}` with the error status (400 invalid args, 500 encode errors, `ServerError` status otherwise).
- [x] wasm32: `async fn name(...)` serializes a derive struct, awaits `ayas::dom::fetch_text("/__ayas/fn/<id>", body)` (POST) and decodes the JSON result; `ayas::ServerError` is re-exported from render-dom for dom-only builds.
- [x] `ayas_render_dom::{ServerError, fetch_text, spawn}`; `ayas::spawn` is a no-op on the server build; facade prelude exports `spawn`, `server`.
- [x] Facade tests: JSON round-trip (double 21 -> 42), error mapping (400 + `"nope"`), success string, invalid argument body.

### S15-003: Build registration and template dependencies

| Field | Value |
| --- | --- |
| **Ticket ID** | S15-003 |
| **Title** | Server fn scanner, generated `POST /__ayas/fn/<id>` routes, duplicate-id error, serde in template/islands crates |
| **Priority** | P0 |
| **Type** | Build |
| **Estimated Effort** | S |
| **Source Finding** | PRD 7.3; FR-S1 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `scan_server_fns(app_root)` scans `app/` (including `_private`) for `#[server]`; `BuildError::DuplicateServerFn` on id collisions.
- [x] `generate_routes` appends `.route(::ayas::http::Method::POST, "/__ayas/fn/<id>", |ctx| module::__ayas_server_handler_<fn>(ctx))`; unit test covers the generated route.
- [x] Template `Cargo.toml` (and generated islands crate) depend on `serde` (derive) and `serde_json`.
- [x] End-to-end on the VM: POST `/__ayas/fn/shift` with `{"value":5}` returns `105`, bad JSON returns 400 `{"error":"invalid arguments: ..."}`, and the wasm island calls the server function from the browser (`server: 104`).

### S15-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S15-004 |
| **Title** | Run the gate, commit `artifacts/m1/sprint-15.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M1.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m1/sprint-15.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(server): server functions + request cache (p0)

- S15-001: request body and per-request memo cache
- S15-002: #[server] macro and wasm fetch client stubs
- S15-003: build registration and template serde dependencies
- S15-004: gate report artifacts/m1/sprint-15.json"
```
