# Sprint 30: P0 PPR route mode, shell export and demo

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | PPR server/build integration and demo |
| **Sprint Goal** | Pages with `pub const PPR: bool = true;` register `.page_ppr`, stream shell + hole swap chunks, export their shell to `.ayas/static`, and the blog template gains a `/preview` PPR page with a Suspense hole + island verified by the CLI gate |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Server / Build / CLI |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` FR-V4; `sprint-planning/PLAN-M3.md` |
| **Depends On** | Sprint 29 (Suspense/stream renderer) |
| **Status** | ✅ Complete, commit 5205d18 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-30.json`.

## Tickets

### S30-001: `Router::page_ppr` and streamed terminal response

| Field | Value |
| --- | --- |
| **Ticket ID** | S30-001 |
| **Title** | `Router::page_ppr(pattern, handler)`; GET streams shell chunk + `hole_swap_chunk`s via `Body` stream; HEAD returns shell only; header `x-ayas-ppr: stream` |
| **Priority** | P0 |
| **Type** | Server |
| **Estimated Effort** | M |
| **Source Finding** | FR-V4; M3 plan row 30 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Router::page_ppr(pattern, handler: impl Fn(&RequestContext) -> Result<Node, ServerError> + Send + Sync + 'static)` registers a GET/HEAD entry (Handler::PprPage); 405 Allow includes HEAD like other pages.
- [x] Terminal: call `ayas_render_ssr::render_document_stream(&node)`; respond 200 `content-type: text/html; charset=utf-8`, header `x-ayas-ppr: stream`; GET body is a stream of chunks: first the shell, then one `hole_swap_chunk(id, html)` per hole (use axum `Body::from_stream` over `tokio_stream::iter` or equivalent already used by SSE; if no holes, still return the shell, header remains; HEAD has empty body).
- [x] Errors from the page handler go through the normal error path (not cached, no partial HTML).
- [x] Middleware wraps PPR responses like other pages.
- [x] Integration tests: page with two Suspense holes -> GET body equals shell + two swap chunks in order, header values, HEAD body empty; `Server::ppr_shell`-style helper is added as `pub(crate)` for S30-002.

### S30-002: Build detection, generator and shell export

| Field | Value |
| --- | --- |
| **Ticket ID** | S30-002 |
| **Title** | `ayas-build` `PPR` marker -> `.page_ppr` + `ppr_routes()`; `ayas-server::export_site(router, static_routes, ppr_routes, out_dir)`; template `main` uses it; `export_static` kept |
| **Priority** | P0 |
| **Type** | Build / Server |
| **Estimated Effort** | M |
| **Source Finding** | FR-V4; M3 plan row 30 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-build` parses `pub const PPR: bool = true;` in page sources (helper like `REVALIDATE`); precedence: `STATIC` wins, then PPR, then `REVALIDATE`; PPR pages register `.page_ppr(pattern, |ctx| Ok(call))` and are listed in generated `pub fn ppr_routes() -> &'static [&'static str]` (only static-pattern routes without `[` segments; dynamic PPR routes still register `.page_ppr` but are not exported; document).
- [x] Generated `ppr_routes()` exists next to `static_routes()`; unit tests for PPR page generation, static precedence, ppr_routes content.
- [x] `ayas-server::ssg`: `pub fn export_site(router: Router, static_routes: &[&str], ppr_routes: &[&str], out_dir: &Path) -> Result<usize, ServerError>` renders static routes as today (full HTML) and PPR routes as shell-only HTML via `render_document_shell` of the page node (no holes, no swap scripts; fallback markup present); returns total files written; `export_static` keeps its signature and delegates with empty ppr routes; duplicate route between lists not double counted (static wins).
- [x] Facade re-exports `export_site`; the shared `MAIN_RS` template in the CLI scaffold calls `ayas::export_site(router, generated::static_routes(), generated::ppr_routes(), Path::new(&dir))`; scaffold tests updated.
- [x] Server tests for `export_site`: static route writes full HTML, PPR route writes shell with `<ayas-suspense data-ayas-hole="0">fallback</ayas-suspense>` and does not contain hole content text; counts.

### S30-003: Blog `/preview` PPR page and CLI gate checks

| Field | Value |
| --- | --- |
| **Ticket ID** | S30-003 |
| **Title** | Blog template `app/preview/page.rs` (`PPR`, Suspense hole containing `post_island`); CLI gate verifies streamed dev response and shell static file |
| **Priority** | P0 |
| **Type** | Template / Tests |
| **Estimated Effort** | M |
| **Source Finding** | M3 exit (PPR demo) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Blog template adds `app/preview/page.rs`: `use ayas::prelude::*; #[path = "../../_components/post_view.rs"] mod post_view; pub const PPR: bool = true;` page with title "Preview", falls back to `<p>"Loading preview..."</p>` inside `<Suspense fallback={rsx!{ <p>"Loading preview..."</p> }}>` and hole content renders the `post_island("preview", "Preview hole")` (island inside the hole) plus a paragraph "Streamed hole".
- [x] `ayas build` of the blog exports `.ayas/static/preview/index.html` as shell only (contains `<ayas-suspense data-ayas-hole="0">` and "Loading preview...", does NOT contain "Streamed hole" or `<ayas-island`).
- [x] CLI gate blog `verify_blog`: GET `/preview` 200 contains shell fallback marker, `data-ayas-ppr="0"`, "Streamed hole" and `<ayas-island`; static export check asserts preview shell file exists and lacks "Streamed hole". Scaffold/CLI tests updated; existing blog checks still pass.
- [x] Orchestrator will browser-verify that the streamed island inside the hole hydrates (documented in sprint close notes).

### S30-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S30-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-30.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-30.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(server): PPR route mode and shell export (p0)

- S30-001: Router::page_ppr streamed response
- S30-002: PPR codegen and export_site shells
- S30-003: blog /preview PPR page and CLI gate checks
- S30-004: gate report artifacts/m3/sprint-30.json"
```
