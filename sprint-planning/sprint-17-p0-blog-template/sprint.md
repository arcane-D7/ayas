# Sprint 17: P0 Blog template (static + island + server function)

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Blog template and M1 exit scenario |
| **Sprint Goal** | `ayas new blog --template blog` scaffolds a 3-page blog (static `/` and `/about`, server-rendered `/posts/[slug]` with an island and server functions); `ayas dev` serves it and `ayas build` exports the static pages and island bundle; the CLI gate verifies both |
| **Duration Estimate** | ~0.5 day |
| **Priority** | P0 |
| **Sprint Type** | CLI / Template |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/PRD.md` 12 (M1 exit), 5.6; `sprint-planning/PLAN-M1.md` |
| **Depends On** | Sprints 11 to 16 |
| **Status** | ✅ Complete, commit 860d7f5 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m1/sprint-17.json`.

## Tickets

### S17-001: Blog template files

| Field | Value |
| --- | --- |
| **Ticket ID** | S17-001 |
| **Title** | `app/layout.rs`, static `app/page.rs` + `app/about/page.rs`, `app/posts/[slug]/page.rs`, `app/_components/post_view.rs` (`#[server] load_post`, `#[server] ping`, `#[island] post_island`) |
| **Priority** | P0 |
| **Type** | Template |
| **Estimated Effort** | M |
| **Source Finding** | PRD 12 (M1 exit); FR-R1, FR-V2, FR-S1 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Root layout wraps every page in the html shell with `/style.css` and the `/islands-init.js` module script.
- [x] Home and about export `pub const STATIC: bool = true;`; the post page reads `slug` from `RequestContext`, calls `load_post` (returns 404 ServerError -> friendly page) and renders `post_island(slug, title)`.
- [x] `post_island` renames the headline on click and calls `ping` through the wasm client stub (`spawn` + `ask` under `cfg(target_arch = "wasm32")`).
- [x] Template README documents the 3 pages, the island and the server functions.

### S17-002: `ayas new --template blog`

| Field | Value |
| --- | --- |
| **Ticket ID** | S17-002 |
| **Title** | `Template::{Hello, Blog}`, `--template hello|blog` parsing, nested template dirs created by `write_file` |
| **Priority** | P0 |
| **Type** | CLI |
| **Estimated Effort** | S |
| **Source Finding** | PRD 5.6, FR-CLI (`ayas new <name> [--template]`) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas new <name> [--template hello|blog]`; default hello; unknown template/option errors.
- [x] `write_file` creates missing parents (`app/about`, `app/posts/[slug]`, `app/_components`).
- [x] Scaffold unit test verifies blog files, `static_routes()` = `["/", "/about"]`, server fn routes `load_post` and `ping`, `#[island]`/`#[server]` markers, layout wrapping.

### S17-003: CLI gate blog scenario

| Field | Value |
| --- | --- |
| **Ticket ID** | S17-003 |
| **Title** | `xtask` CLI gate: build blog (`ayas build`), verify static export + islands bundle, start `ayas dev`, check pages, island markup, server fn POSTs, SIGINT |
| **Priority** | P0 |
| **Type** | DevOps / Tests |
| **Estimated Effort** | M |
| **Source Finding** | PLAN-M1 row 17; M1 exit |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `run_blog` runs `ayas new blog --template blog`, `ayas build` (shared `CARGO_TARGET_DIR`), checks `.ayas/static/index.html`, `.ayas/static/about/index.html`, `islands.js`, `islands_bg.wasm`.
- [x] `verify_blog`: GET `/about`, `/posts/hello-ayas` (title, `ayas-island`, `<ayas-slot`); POST `/__ayas/fn/ping` (`Hello, gate!`) and `/__ayas/fn/load_post` (`The first post`).
- [x] `wait_for_page` helper with early-exit detection; failures carry the dev log tail.

### S17-004: Browser verification of the blog

| Field | Value |
| --- | --- |
| **Ticket ID** | S17-004 |
| **Title** | Real browser on the VM: post page hydrates, rename updates the island, ping returns the server reply |
| **Priority** | P0 |
| **Type** | Verification |
| **Estimated Effort** | XS |
| **Source Finding** | M1 exit criterion (islands + server fn) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Chrome loads `/posts/hello-ayas`: `#island-title` shows "Island: Hello, Ayas".
- [x] Clicking `#rename` updates it to "Island: Hello, Ayas (hydrated)"; clicking `#ping` shows "Hello, Hello, Ayas (hydrated)! (from the server)".
- [x] `ayas build` on the blog exported 2 static pages and the island wasm bundle; `/`, `/about` and the post page return 200.

### S17-005: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S17-005 |
| **Title** | Run the gate, commit `artifacts/m1/sprint-17.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M1.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m1/sprint-17.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(cli): blog template (p0)

- S17-001: blog template files (static pages, post island, server fns)
- S17-002: ayas new --template blog
- S17-003: CLI gate blog scenario
- S17-004: browser verification of hydration and server fn
- S17-005: gate report artifacts/m1/sprint-17.json"
```
