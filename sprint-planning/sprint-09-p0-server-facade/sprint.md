# Sprint 09: P0 Axum facade and SSR dispatch

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Server facade |
| **Sprint Goal** | `ayas-server` exposes its own `Router` and `Server` API over axum, dispatches SSR pages and API routes with `ayas-router` patterns, and passes a tower `Service` integration test |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Server |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/architecture-review-01.md` section 5, PR 9; section 4.6; D-03 |
| **Depends On** | Sprint 06 (`ayas-render-ssr`), sprint 07 (`ayas-router`), sprint 04 (`ayas-core`) |
| **Status** | ✅ Complete, commit 5a15605 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with ten gates. Checkpoint artifact: `artifacts/m0/sprint-09.json`.

## Tickets

### S09-001: Facade vocabulary and body

| Field | Value |
| --- | --- |
| **Ticket ID** | S09-001 |
| **Title** | `http` re-export module, `Body`, `BodyError`, `RequestContext`, `ServerError` |
| **Priority** | P0 |
| **Type** | Server API |
| **Estimated Effort** | S |
| **Source Finding** | Review 4.6 (C-04); D-03 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas_server::http` re-exports `Method`, `StatusCode`, `HeaderMap`, `HeaderName`, `HeaderValue`, `Uri`, `Version`, `Request`, `Response`; axum/tokio/tower types never appear in the public API.
- [x] `Body::{empty, from_text, into_string}`, `From<String>`/`From<&str>`; `BodyError` implements `Display` and `Error`.
- [x] `RequestContext` with `method`, `path`, `params`, `param`, `query`, `headers`, `header`.
- [x] `ServerError { new, internal, not_found, bad_request, status, message }`.

### S09-002: Router and Server dispatch

| Field | Value |
| --- | --- |
| **Ticket ID** | S09-002 |
| **Title** | `Router::{page, route, not_found_page}`, `Server::{new, handle, serve, timeout, body_limit}`, tower `Service` |
| **Priority** | P0 |
| **Type** | Server |
| **Estimated Effort** | M |
| **Source Finding** | Review 4.6; PRD 5.4, 7.2 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Server::new` compiles patterns with `ayas_router::RoutePattern`, sorts static > dynamic > catch-all, and rejects invalid patterns.
- [x] Page routes render `render_document` with `text/html; charset=utf-8`; GET and HEAD; HEAD has an empty body.
- [x] API routes dispatch by method and return the handler response; handler errors become plain-text responses with the error status.
- [x] Unknown paths run `not_found_page` (404) or `Not Found`; known paths with the wrong method return 405 with an `Allow` header.
- [x] `timeout` and `body_limit` options chain; `serve(addr)` binds with tokio and runs the axum fallback dispatcher; `Server` implements `tower::Service<Request<Body>>`.

### S09-003: `RoutePattern` in ayas-router

| Field | Value |
| --- | --- |
| **Ticket ID** | S09-003 |
| **Title** | Public `RoutePattern::parse`, `match_path`, `rank_key`, `segments` |
| **Priority** | P0 |
| **Type** | Routing |
| **Estimated Effort** | S |
| **Source Finding** | Review 4.6 (pattern-driven routing) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Shared path splitting with `RouteTable::match_path`; patterns require a leading `/`; dynamic and catch-all segments reuse router validation.
- [x] Router test covers parse, match, ranks, root and invalid patterns.

### S09-004: Tower integration tests

| Field | Value |
| --- | --- |
| **Ticket ID** | S09-004 |
| **Title** | 12 integration tests: SSR page via `ServiceExt::oneshot`, dynamic params, HEAD, 404/405, API methods, errors, precedence, invalid pattern, options, headers |
| **Priority** | P0 |
| **Type** | Tests |
| **Estimated Effort** | S |
| **Source Finding** | Review PR 9 ("integration test (tower::ServiceExt)") |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `serves_ssr_page_through_tower_service` asserts status, content type and exact doctype-prefixed HTML.
- [x] Tests cover dynamic params with percent-decoding, HEAD, plain and custom 404, 405 with `Allow`, API method/query dispatch, handler error responses, static > dynamic precedence, invalid pattern failure, chained options and request headers.
- [x] axum/tokio/tower additions pass `cargo deny check`.

### S09-005: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S09-005 |
| **Title** | Run the gate, commit `artifacts/m0/sprint-09.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m0/sprint-09.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `sprint-overview.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(server): axum facade + SSR dispatch (p0)

- S09-001: http re-exports, Body, RequestContext, ServerError
- S09-002: Router and Server dispatch, tower Service, serve
- S09-003: RoutePattern in ayas-router
- S09-004: tower integration tests
- S09-005: gate report artifacts/m0/sprint-09.json"
```
