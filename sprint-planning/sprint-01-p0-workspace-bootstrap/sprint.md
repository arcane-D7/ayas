# Sprint 01: P0 Workspace bootstrap: workspace, xtask, CI

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Workspace bootstrap |
| **Sprint Goal** | A fresh clone of `arcane-D7/ayas` builds, lints and gates with one command: `cargo xtask ci` |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | DevOps / Architecture |
| **Primary Owner** | Hermes orchestrator (subagents under smart-router-delegation) |
| **Source** | `docs/architecture-review-01.md` section 5, PR 1; `docs/dev-charter.md` sections 1-3, 13 |
| **Depends On** | None |
| **Status** | ✅ Complete, commit 2f530a5 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

Every ticket must pass its acceptance criteria AND the full health check suite before the sprint commit is made.

## Sprint Goal Statement

M0 needs a workspace that enforces the charter before any product crate exists. The
architecture review fixes PR 1 as "workspace bootstrap + xtask + ci": a root workspace,
the pinned toolchain, the lint, format and deny configuration, the repository meta files,
and a Rust `xtask` binary that runs the gates with one command and writes a JSON report.

This sprint creates no product crate (`crates/*` joins the workspace in sprint 02 when
`ayas-elements` is born). Its value is that every later sprint plugs into the same gate
without editing CI.

## Health Check Commands

Detected from `docs/dev-charter.md` section 13 (`cargo xtask ci` gates 1-7; gates 8-10
join when their crates exist).

| Gate | Command |
| --- | --- |
| GATE | `cargo xtask ci` (single entry point; runs FMT, CLIPPY, TEST, DEPS, SIZE, DENY, DOC) |
| FMT | `cargo fmt --all --check` |
| CLIPPY | `cargo clippy --workspace --all-targets -- -D warnings` |
| TEST | `cargo nextest run --workspace` and `cargo test --doc` |
| DEPS | `cargo xtask check-deps` |
| SIZE | `cargo xtask check-size` |
| DENY | `cargo deny check` |
| DOC | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` |

Checkpoint artifact: `artifacts/m0/sprint-01.json` written by
`cargo xtask ci --report artifacts/m0/sprint-01.json`.

Tooling note: `cargo-nextest` is not installed on the VM yet; install it before the gate
(`cargo install cargo-nextest --locked`) or the TEST gate fails.

## Tickets

### S01-001: Workspace scaffold and toolchain pin

| Field | Value |
| --- | --- |
| **Ticket ID** | S01-001 |
| **Title** | Root workspace, toolchain, format, lint and deny configuration |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | S |
| **Source Finding** | Review PR 1; dev-charter 1-3 |
| **Status** | ✅ Complete |

#### Context

The repository only has `docs/`, `tools/`, `README.md` and the licences. Nothing compiles
yet. Cargo refuses a member glob that matches nothing (`members = ["crates/*"]` fails
until the first crate exists), so the member list starts as `["xtask"]` and gains
`"crates/*"` and `"examples/*"` in the sprints that create those directories.

#### Acceptance Criteria

- [x] `Cargo.toml` with `[workspace]`, `resolver = "3"`, the member list, and
      `[workspace.package]` (version `0.1.0-dev`, edition `2024`, licence `MIT OR
      Apache-2.0`, repository, rust-version `1.97`).
- [x] `rust-toolchain.toml`: channel `1.99.0`, components `rustfmt`, `clippy`.
- [x] `rustfmt.toml` (edition 2024, max width 100), `clippy.toml` (arguments 5, lines 60,
      cognitive complexity 10), `deny.toml` (licence allowlist: MIT, Apache-2.0,
      BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Zlib; advisories and sources on).
- [x] `.cargo/config.toml` with the `xtask` alias, `.editorconfig`, `.gitignore` covering
      `/target`, `.ayas/`, `*.key`, `.env*`.
- [x] `cargo metadata --no-deps` runs clean on a fresh clone.

### S01-002: Repository meta files

| Field | Value |
| --- | --- |
| **Ticket ID** | S01-002 |
| **Title** | CONTRIBUTING, SECURITY, CHANGELOG and README links |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Review PR 1 (section 5 file tree) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `CONTRIBUTING.md`: dev setup (`rustup`), gate command, commit and PR rules.
- [x] `SECURITY.md`: private disclosure address and supported versions.
- [x] `CHANGELOG.md` following Keep a Changelog, with an `Unreleased` section.
- [x] `README.md` links to the docs and keeps the M0 pointer.
- [x] No file uses the em dash or en dash; all prose is English.

### S01-003: `xtask ci` runner with JSON report

| Field | Value |
| --- | --- |
| **Ticket ID** | S01-003 |
| **Title** | `cargo xtask ci` (gates FMT, CLIPPY, TEST, DEPS, SIZE, DENY, DOC) and `--report` |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | M |
| **Source Finding** | Dev-charter 13; sprint skill gate rules |
| **Status** | ✅ Complete |

#### Context

`xtask` is a workspace member (`publish = false`), package `xtask`, binary `xtask`.
It shells out to `cargo` and prints one PASS/FAIL line per gate.

#### Acceptance Criteria

- [x] `cargo xtask ci` runs the gates in charter order and prints `PASS <NAME>` or
      `FAIL <NAME>` per gate; exit code 0 only when every gate passes.
- [x] `cargo xtask ci --quick` runs FMT, CLIPPY and SIZE only.
- [x] `cargo xtask ci --report <path>` writes JSON: `{ "generated_at", "commit",
      "gates": [ { "name", "ok", "ms", "lines" } ] }` and creates parent directories.
- [x] A missing tool (for example `cargo-nextest`) is a FAIL with the exact error line,
      never a skip.
- [x] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
      `cargo nextest run --workspace`, `cargo test --doc`,
      `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` and `cargo deny check`
      all run from the runner.
- [x] Unit tests for the report serialization.

### S01-004: `check-deps` and `check-size`

| Field | Value |
| --- | --- |
| **Ticket ID** | S01-004 |
| **Title** | `cargo xtask check-deps` (layer law) and `cargo xtask check-size` (600 lines) |
| **Priority** | P0 |
| **Type** | Architecture gate |
| **Estimated Effort** | M |
| **Source Finding** | Dev-charter 3 and 2; review 4.1-4.2; finding F-07 |
| **Status** | ✅ Complete |

#### Context

Both gates must handle a workspace with no `ayas-*` crate yet: they read the crate list
from `cargo metadata`; an empty list prints the gate PASS with a note. The rules become
active as crates land.

#### Acceptance Criteria

- [x] `check-deps` maps every `ayas-*` crate to a layer (table in `xtask/src/deps.rs`,
      L0 to L3 from review 4.1), fails on upward or sideways edges, and fails when an L0
      or L1 crate depends on tokio, axum, hyper, tower, async-std or reqwest.
- [x] `check-deps` fails when `ayas-core` contains `cfg(target_os` or `cfg(windows` in
      its sources.
- [x] `check-size` walks `crates/**/*.rs` and `crates/**/*.css`, skips files whose first
      line is `// @generated` or that are listed in `xtask/generated.txt`, and fails
      above 600 lines with `path: lines`.
- [x] Both gates pass on the current tree (no crates) and each has a unit test with a
      temporary fixture.

### S01-005: CI workflow

| Field | Value |
| --- | --- |
| **Ticket ID** | S01-005 |
| **Title** | GitHub Actions: `.github/workflows/ci.yml` runs `cargo xtask ci` |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | S |
| **Source Finding** | Review PR 1 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Workflow triggers on push to `main` and on pull requests.
- [x] Uses the toolchain from `rust-toolchain.toml`, installs `cargo-nextest` and
      `cargo-deny` (pinned versions), then runs
      `cargo xtask ci --report artifacts/m0/sprint-01.json`.
- [x] Uploads the report as an artifact; the job fails when the gate fails.
- [x] Workflow YAML is valid (checked with a YAML parse in the test or locally).

### S01-006: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S01-006 |
| **Title** | Run the gate, commit `artifacts/m0/sprint-01.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m0/sprint-01.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `sprint-overview.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "chore(sprint-01): workspace bootstrap + xtask + ci (p0)

- S01-001: workspace scaffold, toolchain pin, lint/format/deny config
- S01-002: CONTRIBUTING, SECURITY, CHANGELOG, README links
- S01-003: xtask ci runner with --quick and --report
- S01-004: xtask check-deps and check-size gates
- S01-005: GitHub Actions workflow
- S01-006: gate report artifacts/m0/sprint-01.json"
```
