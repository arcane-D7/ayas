# Sprint 16: P0 Static export (SSG)

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Static site export |
| **Sprint Goal** | Pages marked `pub const STATIC: bool = true;` are listed by `generated::static_routes()`; `ayas build` runs the app binary with `--ssg=.ayas/static` and writes `<route>/index.html` through `ayas::export_static` |
| **Duration Estimate** | ~0.5 day |
| **Priority** | P0 |
| **Sprint Type** | Build / SSG |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/PRD.md` 7.2 (Static mode), FR-V1; `PLAN-M1.md` |
| **Depends On** | Sprint 11 (route codegen), sprint 15 |
| **Status** | ✅ Complete, commit 3b2a3c7 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m1/sprint-16.json`.

## Tickets

### S16-001: Static route marking and export

| Field | Value |
| --- | --- |
| **Ticket ID** | S16-001 |
| **Title** | `is_static_page`, `generated::static_routes()`, dynamic-segment error, `ayas::export_static(router, routes, out_dir)` |
| **Priority** | P0 |
| **Type** | Build / SSG |
| **Estimated Effort** | M |
| **Source Finding** | PRD 7.2; FR-V1 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `generate_routes` detects `pub const STATIC: bool = true;` in page sources and emits `pub fn static_routes() -> &'static [&'static str]` sorted with the route table.
- [x] A static page with dynamic segments fails with `BuildError::DynamicStaticRoute`; unit tests cover static routes and the dynamic error.
- [x] `ayas_server::export_static` renders each route through `Server::handle`, requires 200, writes `/` -> `index.html` and `/about` -> `about/index.html`, rejects unsafe segments; unit tests cover success and failing routes.
- [x] Facade re-exports `export_static`; template `main` handles `--ssg=<dir>` before serving; `ayas build [--release]` runs `<binary> --ssg=.ayas/static` after `cargo build`.
- [x] Hello template page marked static; `ayas build` on the VM printed `exported 1 static page(s) to .ayas/static` and wrote `.ayas/static/index.html`.

### S16-002: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S16-002 |
| **Title** | Run the gate, commit `artifacts/m1/sprint-16.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M1.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m1/sprint-16.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(build): static export (p0)

- S16-001: static route marking and export_static
- S16-002: gate report artifacts/m1/sprint-16.json"
```
