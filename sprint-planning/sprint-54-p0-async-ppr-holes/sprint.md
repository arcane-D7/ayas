# Sprint 54: P0 Async PPR data holes

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Shell-first async holes |
| **Sprint Goal** | `Router::page_ppr_async` takes a handler returning a `PprPage` (shell + Send HTML hole futures); the server sends the shell with fallbacks immediately, resolves holes concurrently with a timeout and emits swap chunks as each resolves (success, error or timeout) |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M3.7.md`; PLAN-M3.5 deferred async PPR |
| **Depends On** | Sprints 30, 41 |
| **Status** | ✅ Complete, commit 9055254 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m37/sprint-54.json`.

## Tickets

### S54-001: `PprPage`, `AsyncHole` and shell hole ids

| Field | Value |
| --- | --- |
| **Ticket ID** | S54-001 |
| **Title** | `ayas-server::ppr::{PprPage, AsyncHole, DEFAULT_PPR_HOLE_TIMEOUT}`; handler returns shell `Node` with Suspense fallbacks plus Send futures `Future<Output = Result<String, String>> + Send + 'static`; shell plan exposes hole ids; `ayas_render_ssr` fragment helper |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | Sync Suspense closures evaluated eagerly; no async hole path |
| **Status** | ✅ Complete, commit 9055254 |

#### Acceptance Criteria

- [x] `PprPage::new(shell: Node)`, `PprPage::hole(future)` / `PprPage::hole_boxed(AsyncHole)`, `PprPage::timeout(Duration)` (default `DEFAULT_PPR_HOLE_TIMEOUT = 10s`); `AsyncHole` wraps `Pin<Box<dyn Future<Output = Result<String, String>> + Send + 'static>>` with `AsyncHole::new(fut)`; futures return HTML fragments (documented that `ayas_render_ssr::render_fragment(&node)` or `write_node` can build them on the server after awaiting data; a Send future may await data and then render a locally built Node to a String).
- [x] `ayas-render-ssr` exposes `render_fragment(node: &Node) -> String` (no doctype) and a shell-plan helper returning `(shell_html, hole_ids: Vec<usize>)` in depth-first order for `render_document_shell` output (e.g. `render_document_shell_plan(node) -> ShellPlan { html, hole_ids }`); existing functions unchanged.
- [x] `ayas` facade re-exports `PprPage`, `AsyncHole` under `ayas::ppr` (or `ayas::server` module pattern; check facade) with docs.
- [x] Unit tests: PprPage builder defaults/timeout; pause/shell plan ids for nested Suspense fallbacks match depth-first ids; render_fragment escapes and renders without doctype.

### S54-002: `Router::page_ppr_async`, concurrent streaming and error/timeout contract

| Field | Value |
| --- | --- |
| **Ticket ID** | S54-002 |
| **Title** | `Router::page_ppr_async(pattern, handler)` + `Handler::PprAsyncPage`; `ppr_response_async`: send shell first, spawn hole futures concurrently, swap chunks as they resolve, timeout/error chunks, count mismatch -> 500 before streaming |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | PLAN-M3.7 async PPR |
| **Status** | ✅ Complete, commit 9055254 |

#### Acceptance Criteria

- [x] `Router::page_ppr_async(pattern, |ctx| -> Result<PprPage, ServerError>)` registers GET (+HEAD via existing dispatch rules), participates in middleware, 405 with Allow and HEAD body stripping like other pages; `Handler::PprAsyncPage` dispatch calls the new response function.
- [x] `ppr_response_async`: invokes the handler synchronously (handler error -> normal 500, no `x-ayas-ppr`), renders the shell plan (fallbacks included, no hole content), validates `holes.len() == hole_ids.len()` (mismatch -> 500 with a clear error, no stream headers), then returns `200`, `content-type: text/html; charset=utf-8`, `x-ayas-ppr: stream` with a Send `Body` stream: first chunk = shell (HMR script injected when configured), then each hole future runs concurrently (`tokio::spawn` + channel or equivalent; needs no new heavy deps; add tokio features/time if needed) and yields `hole_swap_chunk(id, html)` as it resolves. Out-of-order completion must be allowed and observable.
- [x] Hole `Ok(html)` -> `hole_swap_chunk(id, &html)`; `Err(message)` -> swap chunk with an escaped error fragment carrying `data-ayas-hole-error="<id>"` and the message; per-hole timeout from `PprPage::timeout` -> error chunk with a message containing `timed out`; stream always terminates after all holes resolve (errors never abort the stream). Shell chunk and all chunks are valid UTF-8; no panics if the client disconnects (send errors ignored).
- [x] Docs in `ppr.rs`/`router.rs`: sync `page_ppr` contract stays (eager sync holes); `page_ppr_async` contract (shell first, Send HTML futures, concurrency, timeout default 10s, error fragments); add docs topic note at close.
- [x] Integration tests `crates/ayas-server/tests/ppr_async.rs` (files <=600): shell arrives before holes and includes fallback HTML only; two holes with synchronization (slow gated future + fast future) show fast chunk arriving while slow is still pending, then slow chunk; error future yields error fragment; timeout with short `PprPage::timeout(30ms)` and slow future yields timed-out fragment; hole count mismatch -> 500 without `x-ayas-ppr`; handler error -> 500; HEAD empty body with headers; POST -> 405 Allow; middleware sees the request. Reuse existing streaming test helpers.

### S54-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S54-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m37/sprint-54.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.7.md) |
| **Status** | ✅ Complete, commit 9055254 |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m37/sprint-54.json` exits 0 on the VM (12 gates).
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.7.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(server): async PPR holes with shell-first streaming (p0)

- S54-001: PprPage, AsyncHole and shell hole plan
- S54-002: page_ppr_async concurrent streaming, timeout and error chunks
- S54-003: gate report artifacts/m37/sprint-54.json"
```
