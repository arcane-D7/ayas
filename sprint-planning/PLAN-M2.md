# Ayas M2 program plan

Goal (PRD section 12, M2 fullstack): API routes and controllers with extractors, middleware,
SSE/WebSocket helpers, Cache Components (ISR + revalidate tags/paths + `#[cache]`), OpenAPI,
`ayas-primitives` v0 (Dialog, Menu, Tabs, Tooltip, Disclosure) and the todo template with
CRUD, cache and SSE. `cargo xtask ci` stays green.

## Rules of the program

- One sprint = one PR = one merge to `main` with a Conventional Commit subject.
- Every sprint closes with the full gate: `cargo xtask ci` exits 0 and writes the JSON
  report `artifacts/m2/sprint-<NN>.json`.
- A gate that cannot run is FAIL, never SKIP.
- Strict sequence: no sprint starts before the previous one is green.
- Orchestrator model (owner rule, 2026-12-27): Hermes plans the tickets, dispatches the
  implementation to subagent batches (max 3 parallel, same-repo writes sequential) with
  complete context, reviews the diffs and runs the gate. Implementation code is written by
  subagents, not by the orchestrator.
- Tickets live in `sprint-planning/sprint-<NN>-<priority>-<slug>/sprint.md`.

## Sprints

| Sprint | Title | Crates | Checkpoint (binary pass) | Status |
|---|---|---|---|---|
| 19 | feat(server): `route.rs` API routes + extractors | ayas-build, ayas-server, ayas | generated GET/POST/... routes per `route.rs`; `Json`/`Query`/`Path` + `json_response` tests | ✅ Complete, commit bddb848 |
| 20 | feat(macros): `#[controller]` + method attributes | ayas-macros, ayas-build | `#[controller("/api/..")] impl` registers methods through generated routes; tests | ✅ Complete, commit f6b6ccd |
| 21 | feat(server): middleware | ayas-server, ayas-build | `Router::middleware(prefix, ..)` onion order from `app/middleware.rs`; header/401 tests | ✅ Complete, commit eafe8bf |
| 22 | feat(server): SSE streaming + WebSocket helper | ayas-server | `Sse` channel streams `text/event-stream`; web socket upgrade path tested | ✅ Complete, commit 86f2a88 |
| 23 | feat(cache): `ayas-cache`, `#[cache]`, revalidate, ISR page cache | ayas-cache, ayas-macros, ayas-server, ayas-build | cache hit/miss/stale headers, `revalidate_tag`/`revalidate_path`, page TTL cache | ✅ Complete, commit 540d02f |
| 24 | feat(server): OpenAPI document | ayas-macros, ayas-server, ayas-build | `/openapi.json` from controllers/routes with schemas; test validates shape | ✅ Complete, commit 0c780e7 |
| 25 | feat(primitives): Dialog + Menu | ayas-primitives | a11y-tree snapshots (open/closed) and keyboard behaviour tests | ✅ Complete, commit 19038c8 |
| 26 | feat(primitives): Tabs + Tooltip + Disclosure | ayas-primitives | a11y-tree snapshots and behaviour tests | ✅ Complete, commit eb8e508 |
| 27 | feat(cli): todo template (CRUD API, cache, SSE) | ayas-cli, ayas-build | `ayas new todo --template todo`; CLI gate runs CRUD, cache headers and SSE | ✅ Complete, commit 42c3310 |
| 28 | docs + M2 close | docs | full gate green, `artifacts/m2/sprint-19..28.json`, README/CHANGELOG | ✅ Complete, commit db211f1 |

## Exit criterion for M2

- `cargo xtask ci` green on `main` with reports `artifacts/m2/sprint-19.json` to
  `sprint-28.json`.
- Todo template: `ayas new todo --template todo && ayas dev` serves CRUD endpoints under
  `/api/todos`, returns cache headers, streams SSE `/api/events`, and the CLI gate checks
  them all.
- `ayas-primitives` v0: Dialog, Menu, Tabs, Tooltip, Disclosure render unstyled semantic
  trees whose a11y snapshots and keyboard behaviour tests pass.

## Limits carried into M2

- M1 handler model stays synchronous (no async handler functions); server functions stay
  sync JSON. Streaming bodies exist only through the dedicated SSE helper.
- PPR (static shell + streamed holes) is deferred to the streaming milestone (M3): it needs
  `<Suspense>`/async holes that the sync renderer does not have. ISR (route TTL cache) and
  tag revalidation are delivered in sprint 23.
- Tower middleware adapter for external `tower-http` layers stays deferred (our own
  middleware comes first).
