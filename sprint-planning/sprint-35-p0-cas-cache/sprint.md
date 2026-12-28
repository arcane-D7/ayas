# Sprint 35: P0 Content-addressed build cache (CAS)

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | CAS cache for CSS and islands |
| **Sprint Goal** | `ayas-build::cache` stores content-addressed blobs in `~/.ayas/cache` (env override `AYAS_CACHE_DIR`) with stats and LRU quota pruning; CSS output and islands bundles are cached and reused on hits; `ayas build --report json` reports `css_cache_hit` and `islands_cache_hit`; CLI gate proves hits on a second build |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Build |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` FR-B1, FR-B4; `sprint-planning/PLAN-M3.md` |
| **Depends On** | Sprint 34 (`BuildReport`, doctor cache stats) |
| **Status** | ✅ Complete, commit 2e6b45c |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-35.json`.

## Tickets

### S35-001: `ayas-build::cache` CAS store

| Field | Value |
| --- | --- |
| **Ticket ID** | S35-001 |
| **Title** | Content-addressed store in `~/.ayas/cache` (override `AYAS_CACHE_DIR`): `load/store/stats/prune/clear`, sha256 keys, atomic writes, mtime touch on hit, LRU quota prune |
| **Priority** | P0 |
| **Type** | Build |
| **Effective Effort** | M |
| **Source Finding** | FR-B4, 7.8 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `crates/ayas-build/src/cache.rs` (pub module) with `pub fn cache_root() -> PathBuf` (`AYAS_CACHE_DIR` if set else `$HOME/.ayas/cache` or `.ayas-cache` fallback), `pub fn hash_bytes(parts: &[&[u8]]) -> String` (sha256 hex, add `sha2 = "0.10"` to ayas-build; `cargo deny check` passes).
- [x] Low-level testable helpers taking a root dir: `load_in(root, key) -> Option<Vec<u8>>` (touches the file mtime on hit), `store_in(root, key, data) -> Result<(), io::Error>` (atomic temp file + rename, creates dirs, key must be hex), `stats_in(root) -> CacheStats { entries: u64, bytes: u64 }`, `prune_in(root, quota_bytes) -> Result<PruneReport { removed: u64, freed_bytes: u64 }>` removing oldest-mtime blobs until bytes <= quota, `clear_in(root) -> Result<u64>` (freed bytes). Convenience wrappers `load`, `store`, `stats`, `prune`, `clear` use `cache_root()`; `pub fn default_quota_bytes() -> u64` from `AYAS_CACHE_QUOTA_MB` (default 10240).
- [x] Unit tests: store/load round trip; missing key None; stats counts; prune with quota bytes forcing eviction (create several blobs, prune to keep newest, verify freed/removed and remaining bytes <= quota); clear; hash_bytes deterministic and differs for different inputs.

### S35-002: CSS cache wiring

| Field | Value |
| --- | --- |
| **Ticket ID** | S35-002 |
| **Title** | `ayas-dev::css::generate` hashes inputs (theme source + scanned app/src `.rs` files) -> cache hit writes `style.css` without compiling; miss compiles and stores |
| **Priority** | P0 |
| **Type** | Build |
| **Effective Effort** | M |
| **Source Finding** | FR-B1/B4 (Turbopack-like persistent cache) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Input key = sha256 over config.css bytes plus every scanned `.rs` file path+bytes (sorted, same set the compiler scans: app dir, src, components if present); deterministic across runs.
- [x] Hit: read cached CSS bytes, write `.ayas/public/style.css`, return `CssOutput` with `cache_hit = true` (add field; update callers), no ayas-style compile; miss: existing compile path, store CSS bytes (non-empty) then return `cache_hit = false`.
- [x] New/edited classes or theme change the key (test key changes when a file changes); CSS output identical on hit vs miss (unit test using a temp cache dir injected via changing cwd-independent helpers: add `generate_with_cache(root, config, cache_dir)` or similar testable function).
- [x] `ayas-dev::build::run` passes the cache result into the `BuildReport` (add `css_cache_hit: bool`, `islands_cache_hit: bool` fields; update serialization tests) and prints `css cache hit` in the human line when hit.

### S35-003: Islands cache wiring

| Field | Value |
| --- | --- |
| **Ticket ID** | S35-003 |
| **Title** | `ayas_build::build_islands` hashes island sources + generated source + framework crates source -> hit restores the three public files; miss builds wasm and stores them |
| **Priority** | P0 |
| **Type** | Build |
| **Effective Effort** | M |
| **Source Finding** | FR-B1/B4 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Cache key = sha256 over: `CARGO_PKG_VERSION` string constant, release flag, facade path string, sorted island files (relative path + bytes), generated islands `lib.rs` source, and framework crate sources/Cargo.toml files under the facade path's parent `crates/*` (sorted, ignoring target/.ayas) so framework edits invalidate the cache.
- [x] Hit (all three blobs `islands.js`, `islands_bg.wasm`, `islands-init.js` present under key suffixes): write them to `.ayas/public` without running cargo/wasm-bindgen; `IslandsOutcome` gains `pub cached: bool` (no-islands case false; update all constructors/callers/tests); build prints `restored from cache` instead of `compiled` on hit.
- [x] Miss: existing build path, then store the three output blobs; store errors warn but do not fail the build.
- [x] Unit tests: cache key changes when an island file or generated source changes; `IslandsOutcome` cached default compile; CLI gate covers real hits.

### S35-004: CLI gate cache-hit check

| Field | Value |
| --- | --- |
| **Ticket ID** | S35-004 |
| **Title** | Hello CLI scenario runs `ayas build --report json` twice (shared target dir) and asserts the second report has `css_cache_hit` and `islands_cache_hit` true |
| **Priority** | P0 |
| **Type** | Tests / DevOps |
| **Effective Effort** | S |
| **Source Finding** | M3 exit (CAS cache) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] New helper `xtask/src/smoke_cache.rs`: runs `ayas build --report json` in the hello project twice with `CARGO_TARGET_DIR` set to the smoke target (same as dev/build scenarios) and the default cache dir; parses the last stdout JSON line of each run; asserts the second has `css_cache_hit == true` and `islands_cache_hit == true` (first run expected miss); returns a summary line `cache: css hit + islands hit`.
- [x] Wired into run_in_temp after doctor check; `cli_smoke.rs` stays <= 600 lines; gate output includes the cache line.
- [x] Full gate run in the subagent (`cargo xtask ci --report /tmp/sprint-35-retry.json`) passes and reports the cache line.

### S35-005: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S35-005 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-35.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-35.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(build): content-addressed cache for CSS and islands (p0)

- S35-001: ayas-build::cache CAS store
- S35-002: CSS cache wiring
- S35-003: islands cache wiring
- S35-004: CLI gate cache-hit check
- S35-005: gate report artifacts/m3/sprint-35.json"
```
