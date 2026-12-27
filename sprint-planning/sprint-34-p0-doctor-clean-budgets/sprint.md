# Sprint 34: P0 `ayas doctor`, `ayas clean`, budgets and build report

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Disk doctor, clean policies and build report |
| **Sprint Goal** | `ayas doctor [--json] [--why <crate>]` reports project disk usage categories, top crates, cache stats and budget warnings; `ayas clean [--all] [--older-than <spec>] [--cache]` frees space; `ayas build --report json` prints a machine-readable build summary; budget settings live in `ayas.toml` |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Build / CLI |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` FR-B1, FR-B3, FR-B7, 7.8; `sprint-planning/PLAN-M3.md` |
| **Depends On** | Sprint 31 (`ayas-dev` config/build modules) |
| **Status** | ✅ Complete, commit 035fc29 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-34.json`.

## Tickets

### S34-001: `ayas doctor`

| Field | Value |
| --- | --- |
| **Ticket ID** | S34-001 |
| **Title** | `ayas-dev::doctor`: collect disk report (target categories, `.ayas` categories, top 20 crates, cache stats, budget/warn thresholds), human table, `--json`, `--why <crate>` |
| **Priority** | P0 |
| **Type** | Dev tooling |
| **Estimated Effort** | M |
| **Source Finding** | FR-B3, FR-B7, 7.8 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-dev::config::Config` gains optional `[budget] max_mb` (default 1536) and `warn_mb` (default 1024) with serde defaults and tests.
- [x] `doctor.rs`: `DirUsage { name, bytes, files }`, `CrateUsage { name, bytes, files }`, `DoctorReport { project_total_bytes, categories: Vec<DirUsage>, top_crates: Vec<CrateUsage>, cache_bytes, cache_entries, budget_bytes, warn_bytes, over_budget: bool, over_warn: bool, warnings: Vec<String> }` (serde Serialize). `collect_report(root: &Path, cache_root: &Path, budget_mb: u64, warn_mb: u64) -> DoctorReport` walks project `target/` categories (`target/debug/deps`, `target/debug/incremental`, `target/debug/build`, `target/debug` remaining, `target/release`, other `target`) and `.ayas/` categories (`gen`, `public`, `static`, remaining), groups `target/debug/deps` files by crate name (strip `lib`, hash suffix after the last `-`) for the top 20, sums cache dir files, sets warnings when total > warn/budget.
- [x] Human render: table of categories with bytes and percent, top crates list, cache line, budget line, warnings with suggestion `ayas clean --all`; `doctor_json(report) -> String` via serde_json.
- [x] CLI `ayas doctor [--json] [--why <crate>]`: prints the table (or JSON), warnings to stdout, exit 0; `--why <crate>` lists matching files under target deps/incremental/build with sizes and total (or a clear "no files found for crate `x`" line).
- [x] Unit tests with a synthetic temp project (fake target/debug/deps `libfoo-abc123.rlib` of known size, incremental file, `.ayas/public` file, cache files): categories sums, top crates ordered, budget/warn flags (e.g. budget 1 MB), JSON shape, `--why` output.

### S34-002: `ayas clean`

| Field | Value |
| --- | --- |
| **Ticket ID** | S34-002 |
| **Title** | CLI `ayas clean [--all] [--older-than <spec>] [--cache]`: remove project `target`/`.ayas`, old files, cache dir; print freed bytes; safety checks |
| **Priority** | P0 |
| **Type** | CLI |
| **Effective Effort** | M |
| **Source Finding** | FR-B3, 7.8 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-dev::clean` (or CLI module, docs + tests): `--all` removes `<project>/target` and `<project>/.ayas` (never follows symlinks, ignores missing dirs); `--older-than 7d|24h|30m|45s` deletes files under both dirs modified before now - duration and then empty dirs; `--cache` empties the cache root (`AYAS_CACHE_DIR` env or `$HOME/.ayas/cache`), combinable with `--older-than`; flags combinable; no flags prints usage error.
- [x] Returns and prints freed bytes as `freed N bytes (X.Y MB)`; refuses to operate when the project root looks unsafe (missing `ayas.toml` and no `.ayas`/`target` present -> message, exit 1).
- [x] Duration parser tests (`7d`, `24h`, `30m`, `45s`, invalid -> error); clean tests on temp dirs: `--all` removes dirs, `--older-than 1d` keeps fresh files, `--older-than 0s` removes them, `--cache` with `AYAS_CACHE_DIR` override (pass cache root explicitly, avoid env mutation in tests).
- [x] CLI usage lines updated (`clean [--all] [--older-than SPEC] [--cache]`, `doctor [--json] [--why CRATE]`).

### S34-003: `ayas build --report json`

| Field | Value |
| --- | --- |
| **Ticket ID** | S34-003 |
| **Title** | `ayas-dev::build::run` returns a `BuildReport`; CLI `--report json` prints one JSON line, `--report <path>` writes it |
| **Priority** | P0 |
| **Type** | Build |
| **Effective Effort** | S |
| **Source Finding** | FR-B1 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `#[derive(Serialize)] pub struct BuildReport { css_bytes, assets, islands_built, islands_count, cargo_ms, ssg_ok, total_ms }` (u64/usize fields); `build::run` keeps the same behaviour and prints human lines as before.
- [x] CLI `ayas build [--release] [--report json|<path>]`: `json` prints the report as the last stdout line (human lines stay before it); any other value writes the JSON to that path and prints `report written to <path>`; invalid uses fallback error is not required (treat any value other than `json` as a path).
- [x] Unit test serializes a report to JSON with the expected keys; CLI gate hello scenario can parse it if added (not mandatory).

### S34-004: CLI gate doctor check

| Field | Value |
| --- | --- |
| **Ticket ID** | S34-004 |
| **Title** | Hello CLI scenario runs `ayas doctor --json` (env without shared CARGO_TARGET_DIR) and asserts project bytes/categories |
| **Priority** | P0 |
| **Type** | Tests / DevOps |
| **Effective Effort** | S |
| **Source Finding** | M3 exit (`ayas doctor`) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] New helper in `xtask/src/smoke_doctor.rs` (keep `cli_smoke.rs` <= 600 lines): runs `target/debug/ayas doctor --json` in the hello project with `CARGO_TARGET_DIR` removed from the child env and `AYAS_CACHE_DIR` pointed at a temp dir, parses stdout JSON, asserts `project_total_bytes > 0`, `categories` includes a `.ayas/public` entry, `over_budget` is a bool, and returns a summary line.
- [x] Wired into the hello scenario before stop_dev (or after, on the project dir); gate output includes the doctor line; `cargo xtask ci` full run passes.

### S34-005: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S34-005 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-34.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-34.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(build): doctor, clean, budgets and build report (p0)

- S34-001: ayas doctor disk report
- S34-002: ayas clean policies
- S34-003: build --report json
- S34-004: CLI gate doctor check
- S34-005: gate report artifacts/m3/sprint-34.json"
```
