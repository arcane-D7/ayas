# Sprint 19: P0 API routes (`route.rs`) and typed extractors

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | API routes and extractors |
| **Sprint Goal** | `app/**/route.rs` modules export HTTP method functions (`GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`, `OPTIONS`) that the route generator registers on the Router; `ayas-server` gains `Json<T>`, `Query<T>`, `Path<T>` extractors and JSON response helpers |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Server / Build |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` 6 FR-S2, 7.3; `sprint-planning/PLAN-M2.md` |
| **Depends On** | M1 complete (sprints 11-18) |
| **Status** | ✅ Complete, commit bddb848 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m2/sprint-19.json`.

## Tickets

### S19-001: `route.rs` registration in `ayas-build`

| Field | Value |
| --- | --- |
| **Ticket ID** | S19-001 |
| **Title** | Replace the M1 `UnsupportedApi` error: scan each `route.rs` for exported HTTP method fns and emit one `.route(Method::<M>, pattern, |ctx| module::<M>(ctx))` per method |
| **Priority** | P0 |
| **Type** | Build |
| **Estimated Effort** | M |
| **Source Finding** | FR-S2; M2 plan row 19 |
| **Status** | ✅ Complete |

#### Context

`crates/ayas-build/src/routes.rs` currently returns `BuildError::UnsupportedApi(file)` for
every `RouteKind::Api` entry from `ayas-router` (`build_routes` yields one `Route { kind: Api,
file: ".../route.rs" }` per directory that has a `route.rs`). `ModuleTable` already declares
one `#[path]` module per unique file and deduplicates. `ayas-server::Router::route(method,
pattern, handler)` exists and takes `Fn(&RequestContext) -> Result<Response<Body>, ServerError>`.

#### Acceptance Criteria

- [x] `scan_route_methods(source) -> Vec<HttpMethodName>` (in `ayas-build`, text scan) finds
  `pub fn GET(`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`, `OPTIONS` (word boundary after the
  name; uppercase only; ignore helper fns, comments and `pub fn get`).
- [x] For every API route the generator adds `.route(::ayas::http::Method::<M>, pattern, |ctx|
  module::<M>(ctx))`; a `route.rs` with no HTTP method function fails with
  `BuildError::EmptyApiRoute(file)`.
- [x] Remove `BuildError::UnsupportedApi` (or keep only if still used) and update the build
  tests: API route registration (GET+POST on one file), empty route error, method filtering.
- [x] Duplicate method+pattern registration cannot happen (router scanner already yields one
  Api route per directory).

### S19-002: Extractors and JSON helpers in `ayas-server`

| Field | Value |
| --- | --- |
| **Ticket ID** | S19-002 |
| **Title** | `ayas_server::{Json<T>, Query<T>, Path<T>}` with `from_request(&RequestContext)`, and `json_response`/`json_with_status` |
| **Priority** | P0 |
| **Type** | Server |
| **Estimated Effort** | M |
| **Source Finding** | FR-S2 extractors; M2 plan row 19 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Json<T: DeserializeOwned>::from_request(ctx)` parses `ctx.body_bytes()` with
  `serde_json`; malformed body -> `ServerError::bad_request` with a message naming JSON.
- [x] `Query<T: DeserializeOwned>::from_request(ctx)` parses `ctx.query().unwrap_or("")` with
  `serde_urlencoded`; malformed -> `ServerError::bad_request`.
- [x] `Path<T: DeserializeOwned>::from_request(ctx)` builds a query string from
  `ctx.params()` and deserializes it with `serde_urlencoded` (so `struct Params { id: String }`
  works); missing field -> `ServerError::bad_request`.
- [x] `json_response<T: Serialize>(value: &T) -> Result<Response<Body>, ServerError>` (200,
  `content-type: application/json`) and `json_with_status(status, value)` (same, custom
  status).
- [x] Dependencies added to `ayas-server`: `serde` (derive not required), `serde_json`,
  `serde_urlencoded`; `cargo deny check` passes.
- [x] Facade re-exports `Json`, `Query`, `Path`, `json_response`, `json_with_status` under
  `ssr`.
- [x] Integration test in `crates/ayas-server/tests/server.rs`: an API route uses
  `Path`, `Query` and `Json` and `json_with_status`, returns 201 JSON; invalid JSON and
  missing path/query fields return 400 with plain-text errors.

### S19-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S19-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m2/sprint-19.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M2.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m2/sprint-19.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M2.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(server): route.rs API routes + extractors (p0)

- S19-001: route.rs HTTP method registration in ayas-build
- S19-002: Json/Query/Path extractors and JSON response helpers
- S19-003: gate report artifacts/m2/sprint-19.json"
```
