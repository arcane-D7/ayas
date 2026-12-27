# Sprint 31: P0 `ayas-dev` crate, watcher, dev lock, slim dev profile

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Dev orchestrator crate and watcher |
| **Sprint Goal** | New L2 crate `ayas-dev` owns project prepare (config, paths, CSS, assets, routes, islands), a debounced `notify` watcher, the dev process loop with `.ayas/dev/lock`, and the slim dev profile (`CARGO_PROFILE_DEV_DEBUG=0`); `ayas-cli` delegates `dev`/`build` preparation to it |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Dev tooling |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` FR-D1, FR-B7, 7.7; `sprint-planning/PLAN-M3.md` |
| **Depends On** | M2/M3 current state (sprints 19-30) |
| **Status** | ✅ Complete, commit 4e4aaf8 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-31.json`.

## Tickets

### S31-001: `ayas-dev` crate and CLI delegation

| Field | Value |
| --- | --- |
| **Ticket ID** | S31-001 |
| **Title** | Create `crates/ayas-dev` (L2) with config, paths, prepare, css, assets moved from `ayas-cli`; CLI `dev`/`build` use it; deps allowlist edges added |
| **Priority** | P0 |
| **Type** | Refactor |
| **Estimated Effort** | M |
| **Source Finding** | PRD tree (`ayas-dev`), 7.7 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `crates/ayas-dev` (forbid unsafe, README, docs public items) exposes `config::Config` (load + tests moved), `paths` (`facade_path`, `app_binary`), `css` (theme scan/compile + tests moved), `assets` prepare, `generate::{routes, prepare}`, and `dev::run(root, port_override, host_override)`, `build::run(root, release)`.
- [x] `ayas-cli` depends on `ayas-dev`; its `dev`/`build` commands delegate; scaffold/todo templates, `new`, and CLI tests stay in the CLI; `USAGE` unchanged except where sprint docs require.
- [x] `xtask/src/deps.rs` ALLOWED_SAME_LAYER adds `("ayas-cli", "ayas-dev")` and `("ayas-dev", "ayas-build")` with comments; `cargo xtask check-deps` (or deps tests) passes; no duplicate logic left behind (delete moved CLI modules).
- [x] Console messages the CLI gate expects stay identical (`Ayas dev server: http://<addr>`, `islands: N component(s) compiled`, `created <dir>`, `built; run the binary ...`).

### S31-002: Watcher, dev lock and slim dev profile

| Field | Value |
| --- | --- |
| **Ticket ID** | S31-002 |
| **Title** | `notify`-based debounced watcher; `.ayas/dev/lock` JSON; `CARGO_PROFILE_DEV_DEBUG=0` for dev builds and islands |
| **Priority** | P0 |
| **Type** | Dev tooling |
| **Estimated Effort** | M |
| **Source Finding** | FR-D1, FR-B7, 7.7 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Watcher watches `app/`, `src/`, `components/`, the css file (or its directory), `ayas.toml`; ignores `target`, `.ayas`, `.git`; debounces bursts (config `debounce_ms` default 80 ms, optional `debounce_ms` field in `ayas.toml`, backward compatible) and reports the changed paths; falls back gracefully when `notify` cannot watch (log a warning plus a slow poll).
- [x] Unit tests: touching a file yields at least one change notification within 2 s; a burst of several writes coalesces to one notification after debounce; files under `.ayas`/`target` are ignored.
- [x] `.ayas/dev/lock` is written as JSON with `pid`, `host`, `port`, `started_at` (unix seconds) before/while the app runs and removed on clean shutdown (Ctrl-C handler); a stale lock is overwritten; JSON parseable by serde_json.
- [x] Dev builds run `cargo build` and the islands wasm crate with env `CARGO_PROFILE_DEV_DEBUG=0` (no full DWARF); release builds stay untouched.
- [x] `ayas-dev` depends on `notify` (license MIT); `cargo deny check` passes; new dependencies documented in README.

### S31-003: CLI gate lock check and tests

| Field | Value |
| --- | --- |
| **Ticket ID** | S31-003 |
| **Title** | CLI gate asserts `.ayas/dev/lock` exists with the running port during hello `ayas dev`; config/watcher tests pass |
| **Priority** | P0 |
| **Type** | Tests |
| **Estimated Effort** | S |
| **Source Finding** | M3 exit (dev surface) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `xtask/src/cli_smoke.rs` (or extracted helper module to stay <= 600 lines) reads `<project>/.ayas/dev/lock` after the hello dev server is ready, parses JSON, and asserts `port` equals the requested port and `pid` > 0.
- [x] Existing hello/blog/todo dev and build gate scenarios still pass; all moved config/css/assets tests pass in `ayas-dev`.
- [x] New tests cover `debounce_ms` default and custom value in `ayas.toml`.

### S31-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S31-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-31.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-31.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(dev): ayas-dev watcher, lock and slim profile (p0)

- S31-001: ayas-dev crate and CLI delegation
- S31-002: notify watcher, .ayas/dev/lock, debug=0 dev profile
- S31-003: CLI gate lock check
- S31-004: gate report artifacts/m3/sprint-31.json"
```
