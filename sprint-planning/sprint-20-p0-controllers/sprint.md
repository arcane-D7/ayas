# Sprint 20: P0 Controllers (`#[controller]`)

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Controllers |
| **Sprint Goal** | `#[controller("/prefix")] impl Api { #[get("/")] fn list(ctx) ... }` expands to the untouched impl plus `__ayas_controller_register(router)`; the build generator discovers controller files under `app/` and chains their registrations into `generated::register` |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Macros / Build |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` 6 FR-S3; `sprint-planning/PLAN-M2.md` |
| **Depends On** | Sprint 19 (API routes + extractors) |
| **Status** | ✅ Complete, commit f6b6ccd |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m2/sprint-20.json`.

## Tickets

### S20-001: `#[controller]` attribute macro

| Field | Value |
| --- | --- |
| **Ticket ID** | S20-001 |
| **Title** | `ayas-macros`: parse `#[controller("/prefix")] impl Type`, method attrs `#[get/post/put/patch/delete/head/options("...")]`, generate `pub fn __ayas_controller_register(router) -> router` |
| **Priority** | P0 |
| **Type** | Macros |
| **Estimated Effort** | M |
| **Source Finding** | FR-S3; M2 plan row 20 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Attribute `#[controller]` on an inherent impl: prefix must be a string literal starting with `/`; trait impls, generic impls and `self` receivers are syn errors with clear messages; method attributes other than the HTTP method ones are preserved.
- [x] Method attrs `get`, `post`, `put`, `patch`, `delete`, `head`, `options` accept a string path (`#[get("/")]`), a bare attr (`#[get]` = empty), joined with the prefix: `/api/todos` + `/` -> `/api/todos`, `/api/todos` + `/[id]` -> `/api/todos/[id]`, `/` + `/` -> `/`.
- [x] Emits the impl without the HTTP method attributes, plus `pub fn __ayas_controller_register(router: ::ayas::Router) -> ::ayas::Router` chaining `.route(::ayas::http::Method::<M>, "<path>", |ctx| Type::<fn>(ctx))`.
- [x] Sync methods only (async is a syn error in M2).
- [x] Exported as `ayas_macros::controller`, `ayas::controller` and `ayas::prelude::controller`.
- [x] Trybuild fail cases: invalid prefix (`#[controller("api")]`), `self` receiver, async method (re-bless existing UI snapshots).

### S20-002: Build discovery of controller files

| Field | Value |
| --- | --- |
| **Ticket ID** | S20-002 |
| **Title** | `ayas-build` scans `app/**/*.rs` for `#[controller` and chains `module::__ayas_controller_register(router)` in the generated `register` |
| **Priority** | P0 |
| **Type** | Build |
| **Estimated Effort** | S |
| **Source Finding** | FR-S3; M2 plan row 20 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Scanner ignores comments (mask comments/literals like the route method scanner) and dedupes by file.
- [x] Generated `register` builds `let router = router` + page/route chain + `;`, then one `let router = mN::__ayas_controller_register(router);` per controller file, then `router`; existing page/route/server-fn registrations keep working.
- [x] Unit test: temp app with `_controllers/todos.rs` containing `#[controller("/api/todos")]` produces the module declaration and register call; without controllers the output is unchanged conceptually (no register call).
- [x] Controller files under `app/_controllers/` do not confuse the router scanner or the API route scanner.

### S20-003: Facade integration test

| Field | Value |
| --- | --- |
| **Ticket ID** | S20-003 |
| **Title** | `crates/ayas/tests/controllers.rs`: controller with GET `/`, POST `/`, GET `/[id]` served through `Server::handle` |
| **Priority** | P0 |
| **Type** | Tests |
| **Estimated Effort** | S |
| **Source Finding** | FR-S3; M2 exit prep |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Test registers the controller with `__ayas_controller_register(Router::new())`, GET `/api/todos` returns JSON list, POST returns 201 JSON (`json_with_status`), GET `/api/todos/7` reads `ctx.param("id")` and returns it.
- [x] Uses `Json<T>`, `Query<T>` or `RequestContext` accessors as needed; tests pass under `cargo test -p ayas --test controllers`.

### S20-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S20-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m2/sprint-20.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M2.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m2/sprint-20.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M2.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(macros): controllers (p0)

- S20-001: #[controller] and HTTP method attributes
- S20-002: build discovery of controller files
- S20-003: facade controller integration test
- S20-004: gate report artifacts/m2/sprint-20.json"
```
