# Sprint 40: P0 Clean safety and cache quota enforcement

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Clean failures and CAS quota |
| **Sprint Goal** | `ayas clean` reports and fails on partial deletion with explicit scope and symlink safety; CAS stores prune to the configured quota on every store and tests prove `bytes <= quota` |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Fix |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | M3.5 audit findings 3 and 4 |
| **Depends On** | Sprints 34, 35 |
| **Status** | ✅ Complete, commit 04ad6ed |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-40.json`.

## Tickets

### S40-001: Clean reports failures, explicit scope, symlink safety

| Field | Value |
| --- | --- |
| **Ticket ID** | S40-001 |
| **Title** | `ayas-dev::clean` propagates deletion failures in `CleanReport.failures`, refuses symlinked roots, CLI prints scope and exits 1 on partial cleanup |
| **Priority** | P0 |
| **Type** | Fix |
| **Effective Effort** | M |
| **Source Finding** | Audit finding 3 (`crates/ayas-dev/src/clean.rs:61-108`) |
| **Status** | ✅ Complete, commit 04ad6ed |

#### Acceptance Criteria

- [x] `CleanReport` gains `failures: Vec<String>` (path + error); `clean_project` keeps `Result<CleanReport, String>` for fatal validation errors (invalid root, not an Ayas project) and records every failed read_dir/remove_file/remove_dir_all in `failures` instead of ignoring it.
- [x] Deleting is explicit and testable: a small internal seam (e.g. `clean_project_with(root, ..., ops: &mut dyn CleanOps)` with a `RealOps` default) lets tests inject a failing remove to prove failures are recorded, freed bytes still counted for what succeeded, and nothing claims full success. Unit tests: failing remove_file -> report.failures non-empty with path; failing remove_dir_all -> failure recorded; fatal invalid root still Err.
- [x] Symlink safety: a symlinked root (`target` or `.ayas` is a symlink) is refused (recorded as failure, target not followed); symlinks inside the tree are skipped and never followed (test symlink to an outside file and assert outside file survives).
- [x] CLI `ayas clean`: prints explicit scope lines, for `--all`: `scope: project outputs target, .ayas (global cache untouched; add --cache)`; with `--cache`: adds `scope: cache <cache_root>`; prints freed bytes/files and each failure; exits nonzero (1) when `failures` is non-empty; usage/help text documents that `--all` does not include the global cache.
- [x] Existing clean tests updated for the new field; full clean unit suite passes.

### S40-002: CAS quota enforced on stores

| Field | Value |
| --- | --- |
| **Ticket ID** | S40-002 |
| **Title** | `ayas-build::cache` prunes to quota after each store (skips blobs larger than quota), surfaces prune errors, CSS and islands callers warn and continue |
| **Priority** | P0 |
| **Type** | Fix |
| **Effective Effort** | M |
| **Source Finding** | Audit finding 4 (`crates/ayas-build/src/cache.rs:106-160`, `ayas-dev/src/css.rs:77`, `ayas-build/src/islands.rs:310`) |
| **Status** | ✅ Complete, commit 04ad6ed |

#### Acceptance Criteria

- [x] New `store_with_quota_in(root, key, data, quota: u64) -> io::Result<()>`: if `data.len() as u64 > quota`, skip writing and return Ok (documented); otherwise write the blob then `prune_in(root, quota)` and propagate prune errors. `store_in` delegates with `default_quota_bytes()`; public `store` delegates to `store_in(&cache_root(), ...)`.
- [x] Tests in ayas-build: with quota 3 bytes, store "aaaa" then "bb" -> `stats_in(root).bytes <= 3` and newest blob present (or first evicted); blob larger than quota is not stored; prune failure path returns Err (e.g. root where `cas` is a file); existing LRU/hash/stats tests stay.
- [x] CSS (`ayas-dev/src/css.rs`) and islands (`ayas-build/src/islands.rs`) cache stores keep using `store`; a cache error prints a single stderr warning (`warning: cache store failed: ...`) and does not fail the build; CLI gate still sees `cache: css hit + islands hit`.
- [x] Cache module docs state the quota is enforced on every store, default 10 GiB, override `AYAS_CACHE_QUOTA_MB`.

### S40-004: Deterministic MCP client test helper (flake)

| Field | Value |
| --- | --- |
| **Ticket ID** | S40-004 |
| **Title** | `ayas-mcp::client` test stub consumes the full HTTP request before responding so the full gate stops flaking with `Broken pipe` |
| **Priority** | P0 |
| **Type** | Tests / Fix |
| **Effective Effort** | XS |
| **Source Finding** | Full gate failed twice in `ayas-mcp client::tests::decodes_content_length_response` with broken pipe |
| **Status** | ✅ Complete, commit 04ad6ed |

#### Acceptance Criteria

- [x] The test server in `crates/ayas-mcp/src/client.rs` reads headers up to `\r\n\r\n` and then the `Content-Length` body bytes before calling `write_all`; it never writes before the request is fully consumed.
- [x] Both client tests (`decodes_content_length_response`, `decodes_chunked_response`) pass repeatedly (run the test 20 times in a loop with no failure) and the full gate `cargo xtask ci --report /tmp/sprint-40-retry2.json` passes.
- [x] No change to production `post_json` behaviour.

### S40-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S40-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-40.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.5.md) |
| **Status** | ✅ Complete, commit 04ad6ed |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-40.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.5.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "fix(dev): clean failure reporting and CAS quota enforcement (p0)

- S40-001: clean failures, scope and symlink safety
- S40-002: CAS quota enforced on stores
- S40-003: gate report artifacts/m3/sprint-40.json"
```
