# Sprint 21: P0 Middleware (onion order)

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Middleware |
| **Sprint Goal** | `Router::middleware(prefix, h)` wraps matched requests in onion order (`h(RequestContext, Next) -> Result<Response<Body>, ServerError>`); `app/**/middleware.rs` files are discovered by the build and registered for their directory prefix |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Server / Build |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` 6 FR-S4; `sprint-planning/PLAN-M2.md` |
| **Depends On** | Sprint 19 (route registration refactor) |
| **Status** | ✅ Complete, commit eafe8bf |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m2/sprint-21.json`.

## Tickets

### S21-001: `Router::middleware` and `Next` in `ayas-server`

| Field | Value |
| --- | --- |
| **Ticket ID** | S21-001 |
| **Title** | Middleware type, `Next { run(ctx) }`, prefix normalization/ordering, dispatch integration |
| **Priority** | P0 |
| **Type** | Server |
| **Estimated Effort** | M |
| **Source Finding** | FR-S4; M2 plan row 21 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `pub struct Next` with `pub fn run(self, ctx: RequestContext) -> Result<Response<Body>, ServerError>`; `Router::middleware(prefix, handler)` accepts `Fn(RequestContext, Next) -> Result<Response<Body>, ServerError> + Send + Sync + 'static`.
- [x] `Server::new` rejects prefixes that are empty or do not start with `/` or contain `..`; trailing `/` is stripped except root `/`.
- [x] Middleware matches when `prefix == "/"` or the request path equals the prefix or starts with `prefix + "/"`. Ordering: shorter prefix (fewer segments) runs first, ties keep registration order; onion model (before-next, call next, after-next).
- [x] A middleware returning `Err(ServerError)` short-circuits and becomes the plain-text error response with that status (for example 401).
- [x] Middleware wraps pages, API routes, server functions, static files and the 404 response; `RequestContext` passed to handlers keeps matched params/query/headers.
- [x] `pub use middleware::Next` in `ayas-server`, facade re-exports `Next` under `ssr`, prelude exports `Next`; README updated.

### S21-002: `app/**/middleware.rs` discovery

| Field | Value |
| --- | --- |
| **Ticket ID** | S21-002 |
| **Title** | `ayas-build` scans `middleware.rs` files, computes prefixes, chains `.middleware(prefix, module::middleware)` |
| **Priority** | P0 |
| **Type** | Build |
| **Estimated Effort** | S |
| **Source Finding** | FR-S4; `app/middleware.rs` convention |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Scanner walks `app/` for files named `middleware.rs` (skips `_private` dirs, target, .ayas, .git); prefix = directory segments ignoring route groups `(name)`, joined as `/admin` or `/` at the root.
- [x] A dynamic directory (`[slug]`) or catch-all in the middleware directory fails with `BuildError::DynamicMiddleware(file)`.
- [x] Generated `register` adds `let router = router.middleware("<prefix>", mN::middleware);` after the controller registration lines.
- [x] Unit tests: root middleware, `/admin` middleware, group-skipped prefix, dynamic error, commented `// #[controller]` style irrelevant, no middleware produces no `.middleware(` line.

### S21-003: Facade middleware integration test

| Field | Value |
| --- | --- |
| **Ticket ID** | S21-003 |
| **Title** | `crates/ayas/tests/middleware.rs`: root + `/admin` middleware, header attachment, onion order, 401 short-circuit |
| **Priority** | P0 |
| **Type** | Tests |
| **Estimated Effort** | S |
| **Source Finding** | FR-S4 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Root middleware appends `x-order: root` and a response header `x-root: 1`; `/admin` middleware adds `x-admin: 1` and runs after root (assert header order "root,admin" on a header both middlewares append to).
- [x] `/admin` middleware returns `Err(ServerError::new(StatusCode::UNAUTHORIZED, "denied"))` for `/admin` while `/` still returns 200.
- [x] Tests use `Server::handle` with the existing `block_on` pattern (current-thread tokio runtime).

### S21-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S21-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m2/sprint-21.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M2.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m2/sprint-21.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M2.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(server): middleware (p0)

- S21-001: Router::middleware and Next
- S21-002: app/**/middleware.rs discovery
- S21-003: facade middleware integration test
- S21-004: gate report artifacts/m2/sprint-21.json"
```
