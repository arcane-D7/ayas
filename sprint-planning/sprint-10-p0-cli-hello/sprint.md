# Sprint 10: P0 CLI `ayas new` / `dev` / `build` and hello template

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | CLI and hello template |
| **Sprint Goal** | `ayas new hello && ayas dev` serves styled SSR HTML with the `ayas` facade and the `ayas` binary; `cargo xtask ci` stays green with the `CLI` smoke gate |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | CLI / Integration |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/architecture-review-01.md` section 5, PR 10; PRD 12 (M0 exit); D-01, D-16 |
| **Depends On** | Sprints 02 to 09 |
| **Status** | ✅ Complete, commit fb85b57 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with eleven gates (FMT, CLIPPY, TEST, DEPS, SIZE, DENY, DOC, WASM,
SNAP, SCHEMA, CLI). Checkpoint artifact: `artifacts/m0/sprint-10.json`.

## Tickets

### S10-001: Facade crate `ayas`

| Field | Value |
| --- | --- |
| **Ticket ID** | S10-001 |
| **Title** | `crates/ayas`: re-exports (core, `rsx!`, reactive, SSR, server, `http`), `prelude`, default `ssr` feature |
| **Priority** | P0 |
| **Type** | Facade |
| **Estimated Effort** | S |
| **Source Finding** | Review 4.1 (L2 facade); D-01; D-18 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Re-exports `Node`, `NodeData`, `Attr`, `AttrValue`, `Listener`, `Event`, `Key`, `rsx`, `rsx_file`, reactive handles/functions, `render`, `render_document`, `write_node`, `Router`, `Server`, `RequestContext`, `Body`, `BodyError`, `ServerError`, `http`.
- [x] `ayas::prelude` module; `default = ["ssr"]` (presentational in M0).
- [x] `extern crate self as ayas` plus macro `Itself` handling so `rsx!` works in facade doctests and downstream crates (`::ayas`); `check-deps` allows the reviewed `ayas -> ayas-server` same-layer edge.
- [x] Facade README and doctest pass.

### S10-002: `ayas new` scaffolding

| Field | Value |
| --- | --- |
| **Ticket ID** | S10-002 |
| **Title** | Template project (`ayas.toml`, `theme.css`, `app/page.rs`, `src/main.rs`, `Cargo.toml`, `.gitignore`, `README.md`) |
| **Priority** | P0 |
| **Type** | CLI |
| **Estimated Effort** | M |
| **Source Finding** | PRD 5.6 (project layout); D-16 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Name validation (lowercase start, `[a-z0-9_-]`, max 64) and refusal to overwrite an existing directory.
- [x] Generated `Cargo.toml` uses a path dependency to the local facade (`AYAS_FACADE_PATH` override, default `<cli manifest dir>/../ayas`) and opts out of parent workspaces with `[workspace]`.
- [x] Template serves a styled SSR page: `rsx!` page with `theme.css` tokens (`bg-background`, `text-primary`, `rounded-xl`, `hover:bg-primary`, ...), `/style.css` route reading `.ayas/style.css`, entry via `Server::serve_blocking`.
- [x] `ayas-elements` `meta` accepts `charset` (template parses through `rsx!` validation).
- [x] Unit tests cover name validation, created files/content and existing-directory refusal.

### S10-003: `ayas dev`

| Field | Value |
| --- | --- |
| **Ticket ID** | S10-003 |
| **Title** | CSS pipeline (`theme.css` + scanned classes -> `.ayas/style.css`), `cargo build`, run binary with `AYAS_ADDR`, polling watcher, restart, Ctrl-C cleanup |
| **Priority** | P0 |
| **Type** | CLI |
| **Estimated Effort** | M |
| **Source Finding** | PRD 7.7 (M0 subset); FR-CLI; PRD 12 exit criterion |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas.toml` parser (`name`, `app_dir`, `css`, `dev_host`, `dev_port`) with tests.
- [x] CSS compile: `@theme` via `ayas-style::Theme::parse`, scan `app/`, `src/`, `components/` (`.rs`, `.rsx`) with `scan_source`, report unknown classes as warnings, write `.ayas/style.css`; unit tests with temp projects.
- [x] Build/run loop: `cargo build --quiet`, run `<target>/debug/<name>` with `AYAS_ADDR`, poll fingerprint every 300 ms, regenerate CSS and rebuild/restart on changes; Ctrl-C handler kills the child and exits.
- [x] `--port` / `--host` overrides; missing `ayas.toml` and missing binary give actionable errors.

### S10-004: `ayas build`

| Field | Value |
| --- | --- |
| **Ticket ID** | S10-004 |
| **Title** | CSS generation plus `cargo build [--release]` |
| **Priority** | P0 |
| **Type** | CLI |
| **Estimated Effort** | S |
| **Source Finding** | PRD FR-B1; sprint plan row 10 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas build [--release]` regenerates `.ayas/style.css`, prints the scanned file and unknown counts, runs `cargo build`, fails on non-zero status.
- [x] Verified on the `hello` template on the VM (build exit 0, binary serves page, CSS 923 bytes, 404 on unknown path).

### S10-005: `CLI` smoke gate

| Field | Value |
| --- | --- |
| **Ticket ID** | S10-005 |
| **Title** | `cargo xtask ci` runs `ayas new hello` + `ayas dev`, checks page/CSS/404 and SIGINT shutdown |
| **Priority** | P0 |
| **Type** | DevOps / Tests |
| **Estimated Effort** | M |
| **Source Finding** | PLAN checkpoint row 10 (CLI smoke) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `xtask/src/cli_smoke.rs` builds the CLI, runs `ayas new hello` in a temp dir, starts `ayas dev` on a free port with a shared template target dir, polls `GET /` for 200 with "Hello, Ayas", verifies `/style.css` (`--color-primary`, `.bg-primary`, `.mx-auto`, `padding: 1.5rem;`) and `/missing` 404, sends SIGINT and waits for exit; failures include the dev log tail.
- [x] `CLI` gate runs in full `cargo xtask ci` (not `--quick`).

### S10-006: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S10-006 |
| **Title** | Run the gate, commit `artifacts/m0/sprint-10.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m0/sprint-10.json` exits 0 on the VM (11 gates).
- [x] The report file is committed on `main`.
- [x] `sprint-overview.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(cli): ayas new / dev / build (p0)

- S10-001: ayas facade crate and prelude
- S10-002: ayas new template and scaffolding
- S10-003: ayas dev CSS pipeline, build, watcher, Ctrl-C cleanup
- S10-004: ayas build
- S10-005: CLI smoke gate in cargo xtask ci
- S10-006: gate report artifacts/m0/sprint-10.json"
```
