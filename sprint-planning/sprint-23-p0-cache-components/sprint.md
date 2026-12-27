# Sprint 23: P0 Cache (`ayas-cache`, `#[cache]`, revalidate, ISR page cache)

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Cache components (data cache, tags, ISR pages) |
| **Sprint Goal** | New `ayas-cache` crate (in-memory TTL + tags + global store + `revalidate_tag`/`revalidate_path`); `#[cache(ttl = N, tags = [".."])]` macro caches serializable function results; `Router::page_cached` + `pub const REVALIDATE: u64 = N;` cache rendered HTML with `x-ayas-cache: HIT|MISS` |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Cache / Macros / Server |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` 7.4, FR-V3/V5; `sprint-planning/PLAN-M2.md` |
| **Depends On** | Sprint 22 |
| **Status** | ✅ Complete, commit 540d02f |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m2/sprint-23.json`.

## Tickets

### S23-001: `ayas-cache` crate (L1)

| Field | Value |
| --- | --- |
| **Ticket ID** | S23-001 |
| **Title** | `Cache` (max entries, TTL, tags), `CacheStatus::{Hit, Miss}`, `global()`, `revalidate_tag`, `revalidate_path` |
| **Priority** | P0 |
| **Type** | Cache |
| **Estimated Effort** | M |
| **Source Finding** | PRD 7.4 (data cache layer); review 4.1 (`ayas-cache` L1) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Cache::{new, with_capacity, get, insert, get_or_compute, remove, remove_tag, clear, len, is_empty}`; entries hold JSON `String` values, `Option<Instant>` expiry, `Vec<String>` tags; expired `get` removes and returns `None`; eviction drops the oldest inserted entry when over capacity.
- [x] `get_or_compute(key, ttl, tags, compute)` computes outside the lock, inserts the value, returns `(String, CacheStatus)`.
- [x] `global() -> &'static Cache` (`OnceLock`, capacity 1024); `revalidate_tag(tag) -> usize` (count removed); `revalidate_path(path) -> usize` removes tag `path:<path>`.
- [x] Unit tests: hit/miss, TTL expiry (short duration + sleep), tag invalidation, path invalidation, capacity eviction, `clear`.
- [x] Crate README; layer table already has `ayas-cache` L1, no new deps needed.

### S23-002: `#[cache]` attribute macro

| Field | Value |
| --- | --- |
| **Ticket ID** | S23-002 |
| **Title** | `#[cache(ttl = 60, tags = ["todos"], key = "optional")]` on sync functions with serializable args/return |
| **Priority** | P0 |
| **Type** | Macros |
| **Estimated Effort** | M |
| **Source Finding** | FR-V3; PRD 7.4 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Parses `ttl = <int>` (default 60 s), `tags = ["a", "b"]`, optional `key = "literal"`; unknown args are syn errors; rejects async, generics, non-identifier params.
- [x] Expansion (cfg non-wasm32 only): private impl fn `__ayas_cache_impl_<name>`; public wrapper with the same signature serializes args tuple `(&arg,)...` with `serde_json` into `key = "<fn>:<args_json>"` (or the fixed key), returns cached decoded value on hit, otherwise calls the impl, serializes and inserts with TTL and tags, returns the value.
- [x] Expands to code using `::ayas::cache::global()` and `::serde_json`; facade re-exports `ayas_cache as cache`, `revalidate_tag`, `revalidate_path`, macro `cache` (root + prelude); facade depends on `ayas-cache` (L1).
- [x] Facade test `crates/ayas/tests/cache.rs`: `#[cache(ttl = 60, tags = ["items"])]` fn with an `AtomicUsize` counter; same args call twice -> counter 1, value equal; different args -> recompute; `revalidate_tag("items")` -> recompute; fixed `key` bypasses arg serialization.
- [x] Trybuild optional if time allows; at least syn errors covered by unit tests where practical.

### S23-003: ISR page cache (`REVALIDATE`) and server headers

| Field | Value |
| --- | --- |
| **Ticket ID** | S23-003 |
| **Title** | `Router::page_cached(pattern, Duration, handler)`, `x-ayas-cache: HIT|MISS`, build detection of `pub const REVALIDATE: u64 = N;` |
| **Priority** | P0 |
| **Type** | Server / Build |
| **Estimated Effort** | M |
| **Source Finding** | FR-V1 (Isr), FR-V5 (`x-ayas-cache`) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Router::page_cached(pattern, ttl: Duration, handler)` registers a GET/HEAD page stored as cached; `ayas-server` depends on `ayas-cache`; on a miss the handler renders HTML, inserts into `cache::global()` with key `page:<path>`, TTL and tags `["page", "path:<path>"]`; errors are never cached; both hits and misses set `x-ayas-cache: HIT|MISS` with `content-type: text/html; charset=utf-8` (HEAD empty body still cached).
- [x] `ayas-build` detects `pub const REVALIDATE: u64 = N;` in page sources (parse the digits after `=`; static pages win) and emits `.page_cached(pattern, ::std::time::Duration::from_secs(N), |ctx| Ok(...))`; unit test for cached page and static-wins case.
- [x] Server test: `.page_cached("/cached-s23", Duration::from_secs(60), ..)` with an `AtomicUsize`; first GET MISS, second HIT, counter 1, same body; `revalidate_path("/cached-s23")` then GET MISS counter 2. Separate TTL test with a short duration (e.g. 50 ms + sleep 80 ms) showing MISS again.
- [x] README (`ayas-server`) documents page cache headers and `revalidate_path`.

### S23-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S23-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m2/sprint-23.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M2.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m2/sprint-23.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M2.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(cache): ayas-cache, #[cache], revalidate and ISR pages (p0)

- S23-001: ayas-cache TTL/tag store
- S23-002: #[cache] macro
- S23-003: Router::page_cached and REVALIDATE codegen
- S23-004: gate report artifacts/m2/sprint-23.json"
```
