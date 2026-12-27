# Sprint 24: P0 OpenAPI document from controllers

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | OpenAPI |
| **Sprint Goal** | Controller methods annotated with `#[openapi(body = T, query = Q, response = R)]` emit `RouteDoc` descriptors with JSON schemas from `schemars`; `ayas_server::openapi` builds an OpenAPI 3.1 document and generated apps serve it at `GET /openapi.json` when controllers exist |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Server / Macros / Build |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` 6 FR-S6; `sprint-planning/PLAN-M2.md` |
| **Depends On** | Sprint 20 (controllers), sprint 19 (JSON helpers) |
| **Status** | ✅ Complete, commit 0c780e7 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m2/sprint-24.json`.

## Tickets

### S24-001: `ayas_server::openapi`

| Field | Value |
| --- | --- |
| **Ticket ID** | S24-001 |
| **Title** | `openapi::{RouteDoc, document, response}` building OpenAPI 3.1 JSON (`paths`, `operationId`, query parameters, requestBody, responses with schemas) |
| **Priority** | P0 |
| **Type** | Server |
| **Estimated Effort** | M |
| **Source Finding** | FR-S6 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `pub mod openapi` in `ayas-server` with: `RouteDoc { method: String, path: String, operation_id: String, summary: Option<String>, query_schema: Option<serde_json::Value>, body_schema: Option<serde_json::Value>, response_schema: Option<serde_json::Value> }` (derive Debug, Clone, Default), `pub fn document(title: &str, version: &str, routes: &[RouteDoc]) -> serde_json::Value`, `pub fn response(title: &str, version: &str, routes: &[RouteDoc]) -> Result<Response<Body>, ServerError>`.
- [x] Document shape: `{"openapi":"3.1.0","info":{"title":..,"version":..},"paths":{<path>:{"get"|"post"|...:{ "operationId", "summary"?, "parameters": [{"name","in":"query","schema"}] (expand object properties of query_schema when present, one parameter per property; fallback single `query` param when no properties), "requestBody": {"required": true,"content":{"application/json":{"schema": body_schema}}} when body_schema present, "responses":{"200":{"description":"OK","content":{"application/json":{"schema": response_schema or {}}}}}} }}}}`; deterministic key order (sort paths/methods).
- [x] Facade re-exports `pub use ayas_server::openapi;`.
- [x] Unit tests for document shape with and without query/body/response schemas; response helper sets `application/json`.

### S24-002: `#[openapi(...)]` method attribute in `#[controller]`

| Field | Value |
| --- | --- |
| **Ticket ID** | S24-002 |
| **Title** | `#[openapi(body = T, query = Q, response = R, summary = "..")]` parsed by the controller macro; emits `__ayas_openapi_routes() -> Vec<RouteDoc>` using `schemars::schema_for!` |
| **Priority** | P0 |
| **Type** | Macros |
| **Estimated Effort** | M |
| **Source Finding** | FR-S6 (from types) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Controller macro recognizes `#[openapi(...)]` on HTTP method fns; parses `body = Type`, `query = Type`, `response = Type` (bare type paths) and optional `summary = "text"`; unknown keys / bad tokens are syn errors; the attribute is removed from the emitted impl.
- [x] For each documented method emits a `::ayas::openapi::RouteDoc` literal: `method` uppercase string, `path` joined path, `operation_id` `"<TypeIdent>.<fn_ident>"`, `summary`, schemas via `::serde_json::to_value(::schemars::schema_for!(#ty)).unwrap_or(::serde_json::Value::Null)`.
- [x] Emits `pub fn __ayas_openapi_routes() -> ::std::vec::Vec<::ayas::openapi::RouteDoc>` in every controller file (empty vec when no annotations).
- [x] `schemars = "1"` added to the hello/blog template `Cargo.toml` and to `ayas` crate dev-dependencies (facade test); add it to `ayas-server` dev-dependencies if needed; verify `cargo deny check` passes.
- [x] Facade test `crates/ayas/tests/openapi.rs`: controller POST `/api/todos` with `#[openapi(body = NewTodo, query = Filter, response = Todo)]`, structs deriving `schemars::JsonSchema` + serde; `__ayas_openapi_routes()` has 1 doc with operation id; `ayas::openapi::document("Test API","0.1.0",&routes)` has paths `/api/todos.post`, query parameters from Filter properties, requestBody schema properties contain `title`, response schema present; `ayas::openapi::response(..)` served through a Router route returns JSON with `openapi":"3.1.0"`.

### S24-003: Generated `/openapi.json` route

| Field | Value |
| --- | --- |
| **Ticket ID** | S24-003 |
| **Title** | `ayas-build` emits `openapi_routes()` and registers `GET /openapi.json` when controller files exist |
| **Priority** | P0 |
| **Type** | Build |
| **Estimated Effort** | S |
| **Source Finding** | FR-S6 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] When at least one controller file is discovered, generated `register` adds `.route(::ayas::http::Method::GET, "/openapi.json", |_ctx| ::ayas::openapi::response("Ayas API", "0.1.0", &openapi_routes()))` to the chain, and emits `pub fn openapi_routes() -> ::std::vec::Vec<::ayas::openapi::RouteDoc>` collecting `mN::__ayas_openapi_routes()` from every controller module.
- [x] Without controllers, generated routes stay unchanged (no `/openapi.json`, no `openapi_routes`).
- [x] Unit tests in `ayas-build`: controller file produces the route + collector; no controller produces none.

### S24-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S24-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m2/sprint-24.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M2.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m2/sprint-24.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M2.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(server): OpenAPI document (p0)

- S24-001: ayas_server::openapi document builder
- S24-002: #[openapi] controller annotations and schemas
- S24-003: generated /openapi.json route
- S24-004: gate report artifacts/m2/sprint-24.json"
```
