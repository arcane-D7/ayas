# Sprint 11: P0 App graph and route codegen

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Build v0: app graph + generated routes |
| **Sprint Goal** | `ayas-build` scans `app/` with `ayas-router` and generates `.ayas/gen/routes.rs` (modules, nested layouts, not-found); `ayas dev` / `ayas build` / `ayas new` run it and the hello template serves generated routes |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Build |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/PRD.md` 12 (M1), 5.6, FR-R1 to R3; `sprint-planning/PLAN-M1.md` |
| **Depends On** | Sprint 10 (CLI, template) |
| **Status** | ✅ Complete, commit a34710f |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with eleven gates. Checkpoint artifact: `artifacts/m1/sprint-11.json`.

## Tickets

### S11-001: `ayas-build` crate and route generator

| Field | Value |
| --- | --- |
| **Ticket ID** | S11-001 |
| **Title** | `generate_routes` / `write_routes` producing `.ayas/gen/routes.rs` from `scan_dir` |
| **Priority** | P0 |
| **Type** | Build |
| **Estimated Effort** | M |
| **Source Finding** | PRD FR-R1/R2/R3, 5.6; review 4.1 (ayas-build L2) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-build` (L2) depends on `ayas-router` and `thiserror`; `BuildError::{Routes, UnsupportedApi, Io}`.
- [x] Generated file declares one `#[path]` module per unique page/layout/not-found file (absolute paths), wraps each page in its layout chain outermost to innermost, and registers `.page(pattern, |ctx| Ok(...))` plus `.not_found_page` when a `not_found.rs` exists.
- [x] `route.rs` (API route) returns `BuildError::UnsupportedApi`; router conflicts propagate as `BuildError::Routes`.
- [x] `write_routes` creates `.ayas/gen/routes.rs`; unit tests cover page+layout chain, dynamic route, not_found, API error, conflict, empty app and the written path.

### S11-002: CLI wiring and hello template

| Field | Value |
| --- | --- |
| **Ticket ID** | S11-002 |
| **Title** | `ayas dev` / `ayas build` / `ayas new` generate routes; template uses `generated::register` and `page(&RequestContext)` convention |
| **Priority** | P0 |
| **Type** | CLI |
| **Estimated Effort** | M |
| **Source Finding** | PRD 5.6, FR-R1; M1 exit |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas new hello` writes the initial generated routes file; `ayas dev` regenerates routes before each rebuild; `ayas build` regenerates before `cargo build`.
- [x] Template `app/page.rs` exports `pub fn page(_ctx: &RequestContext) -> Node`; `src/main.rs` includes `generated::register(Router::new())` and keeps the `/style.css` route.
- [x] `check-deps` allows the reviewed `ayas-cli -> ayas-build` same-layer edge.
- [x] Unit tests: scaffold test checks `.ayas/gen/routes.rs` with `.page("/")`; CLI gate still passes.

### S11-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S11-003 |
| **Title** | Run the gate, commit `artifacts/m1/sprint-11.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M1.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m1/sprint-11.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(build): app graph + route codegen (p0)

- S11-001: ayas-build route codegen
- S11-002: CLI wiring and hello template
- S11-003: gate report artifacts/m1/sprint-11.json"
```
