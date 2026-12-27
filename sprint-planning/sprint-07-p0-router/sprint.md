# Sprint 07: P0 File routes and typed paths

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Router |
| **Sprint Goal** | `ayas-router` scans the `app/` tree into a validated route table, matches request paths with deterministic precedence and builds percent-encoded URLs from typed params |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Routing |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/architecture-review-01.md` section 5, PR 7; PRD 7.1, 9.1; D-16 |
| **Depends On** | Sprint 01 conventions (no runtime dependency on earlier crates) |
| **Status** | ✅ Complete, commit 9c05c62 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with ten gates. Checkpoint artifact: `artifacts/m0/sprint-07.json`.

## Tickets

### S07-001: `app/` scanner and conflict detection

| Field | Value |
| --- | --- |
| **Ticket ID** | S07-001 |
| **Title** | `scan_dir`, `build_routes`, special files, groups, private folders, segment validation, conflicts |
| **Priority** | P0 |
| **Type** | Routing |
| **Estimated Effort** | M |
| **Source Finding** | PRD FR-R1 to FR-R3, FR-R5; review 4.1 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Special files: `page.rs`, `route.rs`, `layout.rs`, `loading.rs`, `error.rs`, `not_found.rs`, `middleware.rs`; other `.rs` ignored.
- [x] Private `_` folders skipped at every depth; `(group)` folders add no URL segment and carry layouts.
- [x] Dynamic `[name]` and catch-all `[...name]` segments; lowercase validation for static, param and group names; `..` traversal rejected.
- [x] Route fields: pattern, segments, kind, file, layouts (outer to inner), nearest loading/error/not_found, middleware chain.
- [x] URL-shape conflicts (duplicate dynamic names, group duplicate, page+route in one folder) fail with `RouteError::Conflict` naming both files; `scan_dir` reports `RouteError::Io` for a missing app directory.

### S07-002: Matcher and precedence

| Field | Value |
| --- | --- |
| **Ticket ID** | S07-002 |
| **Title** | `RouteTable::match_path` with static > dynamic > catch-all, normalization, decoded params and typed parsing |
| **Priority** | P0 |
| **Type** | Routing |
| **Estimated Effort** | M |
| **Source Finding** | PRD FR-R2 to FR-R4, 7.1 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Routes sorted by segment rank (static 0, dynamic 1, catch-all 2); first match wins.
- [x] Trailing slash, query and fragment ignored; `+` stays literal; `%XX` decoded in params (invalid escapes kept); catch-all joins remaining segments with `/`.
- [x] `Match::param`, `Match::params`, `Match::parse_param::<T>()` for typed params.

### S07-003: URL builder and percent helpers

| Field | Value |
| --- | --- |
| **Ticket ID** | S07-003 |
| **Title** | `Route::url(&[(&str, &str)])`, `percent_encode`, `percent_decode` |
| **Priority** | P0 |
| **Type** | Routing |
| **Estimated Effort** | S |
| **Source Finding** | PRD FR-R4 (typed links) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Missing params return `RouteError::MissingParam`; empty catch-all returns `RouteError::InvalidParam`; root route builds `/`.
- [x] Unreserved characters pass through; space, `/` and other bytes encode as `%XX`; catch-all encodes each component and joins with `/`.
- [x] `percent_encode`/`percent_decode` round-trip ASCII and UTF-8 (`%C3%A9` -> `é`).

### S07-004: `app/` fixture and tests

| Field | Value |
| --- | --- |
| **Ticket ID** | S07-004 |
| **Title** | Temporary `app/` fixture with pages, dynamic, catch-all, group, API, private folder; 19 integration tests |
| **Priority** | P0 |
| **Type** | Tests |
| **Estimated Effort** | S |
| **Source Finding** | Review PR 7 ("test with an `app/` fixture") |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Fixture covers static, dynamic (with encoded value), catch-all, group layout, API route, private folder, plain module, loading/error/not_found/middleware.
- [x] Tests cover scanning order, attachments, precedence, normalization, decoding, URL building, typed params, percent helpers, all conflict classes and invalid segments.

### S07-005: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S07-005 |
| **Title** | Run the gate, commit `artifacts/m0/sprint-07.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m0/sprint-07.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `sprint-overview.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(router): file routes + typed paths (p0)

- S07-001: app/ scanner, special files, groups, validation, conflicts
- S07-002: path matcher with static > dynamic > catch-all precedence
- S07-003: typed URL builder and percent helpers
- S07-004: app/ fixture and 19 integration tests
- S07-005: gate report artifacts/m0/sprint-07.json"
```
