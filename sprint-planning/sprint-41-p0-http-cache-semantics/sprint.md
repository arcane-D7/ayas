# Sprint 41: P0 HTTP and page cache semantics

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | HEAD everywhere, query-aware page cache, PPR error contract |
| **Sprint Goal** | HEAD requests never return a body (static, 404, API/page routes) while keeping headers; page cache keys include the raw query string and path revalidation clears all variants; PPR eager-hole evaluation and error contract documented and tested |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Fix |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | M3.5 audit findings 5 and 6, PPR note |
| **Depends On** | Sprints 21, 23, 30 |
| **Status** | ✅ Complete, commit 774246b |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-41.json`.

## Tickets

### S41-001: HEAD suppresses bodies on every terminal path

| Field | Value |
| --- | --- |
| **Ticket ID** | S41-001 |
| **Title** | Global HEAD body stripping (static files, configured 404, page/API responses) preserving status and headers like Content-Type/Content-Length |
| **Priority** | P0 |
| **Type** | Fix |
| **Effective Effort** | M |
| **Source Finding** | Audit finding 5 (`crates/ayas-server/src/server.rs:449-472,551-597`) |
| **Status** | ✅ Complete, commit 774246b |

#### Acceptance Criteria

- [x] The server strips the body for any response to a HEAD request at the outermost response stage (after middleware), preserving status and all headers; when the body has an exact size hint and no Content-Length header, set Content-Length to that size (skip when unknown, e.g. streams); existing page/PPR HEAD paths keep their statuses (GET+HEAD routes, 405 with Allow otherwise).
- [x] Static file HEAD: 200, correct Content-Type, Content-Length of the file, empty body (test).
- [x] Missing path HEAD: 404 (configured 404 page headers preserved), empty body (test); GET 404 still returns the HTML body (existing tests stay).
- [x] Middleware still runs for HEAD (add a middleware counter/header test); body suppression happens after middleware so headers added by middleware survive.
- [x] Integration tests in `crates/ayas-server/tests/` (new file or existing server/ppr tests; keep files <=600 lines).

### S41-002: Page cache key includes query string, path revalidation clears variants

| Field | Value |
| --- | --- |
| **Ticket ID** | S41-002 |
| **Title** | `page_cached` keys on path + raw query; `revalidate_path` clears every query variant; header-varying contract documented |
| **Priority** | P0 |
| **Type** | Fix |
| **Effective Effort** | M |
| **Source Finding** | Audit finding 6 (`crates/ayas-server/src/page_cache.rs:18-27`) |
| **Status** | ✅ Complete, commit 774246b |

#### Acceptance Criteria

- [x] Cache key = path when query is empty, otherwise `path?raw_query`; the handler receives the real context and output can differ per query. Store keys/variants so `revalidate_path(path)` removes the path itself and all `path?...` variants (and tag revalidation still works).
- [x] Integration tests (`crates/ayas-server/tests/cache.rs` or new): page handler echoes query; `/v?a=1` MISS then HIT, `/v?a=2` MISS with different body then HIT, `x-ayas-cache` headers correct; revalidate_path("/v") then both variants MISS; page without query still HIT.
- [x] Doc comments on `Router::page_cached` and the cache docs topic state the contract: key is path + raw query string; pages that vary on request headers/cookies must not use the page cache; ISR TTL and revalidate semantics unchanged.
- [x] Existing cache/ISR tests pass (including todo template cache headers in CLI gate).

### S41-003: PPR error and eager-hole contract

| Field | Value |
| --- | --- |
| **Ticket ID** | S41-003 |
| **Title** | Document and test that page_ppr runs the handler synchronously and evaluates holes before streaming; handler error returns a 500 response with no PPR stream headers |
| **Priority** | P0 |
| **Type** | Docs / Tests |
| **Effective Effort** | S |
| **Source Finding** | Audit PPR note; PLAN-M3.5 deferred item |
| **Status** | ✅ Complete, commit 774246b |

#### Acceptance Criteria

- [x] Doc comments in `ayas-server/src/ppr.rs` (`ppr_response`) and `Router::page_ppr` state: the handler runs before the response is returned, hole closures are evaluated eagerly by the sync renderer before chunks are sent, the body stream is Infallible, and handler errors surface as a normal 500 response; async hole data is M4 work.
- [x] Integration test in `crates/ayas-server/tests/ppr.rs`: a page_ppr handler returning an error yields status 500, no `x-ayas-ppr` header, and a non-streaming body (or empty as currently designed); a successful page still sends `x-ayas-ppr: stream` and shell + hole chunk.
- [x] Bundled docs (`crates/ayas-mcp/docs/*.md`) and README limits do not claim non-blocking async hole data; grep for "async" claims and align wording.

### S41-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S41-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-41.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.5.md) |
| **Status** | ✅ Complete, commit 774246b |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-41.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.5.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "fix(server): HEAD body suppression, query-aware page cache and PPR contract (p0)

- S41-001: HEAD suppresses bodies on every terminal path
- S41-002: page cache query key and variant revalidation
- S41-003: PPR eager-hole and error contract
- S41-004: gate report artifacts/m3/sprint-41.json"
```
