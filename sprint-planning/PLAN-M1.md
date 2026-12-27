# Ayas M1 program plan

Goal (PRD section 12, M1 core): a blog template with 3 pages using static rendering,
islands (wasm hydration) and a server function; `cargo xtask ci` stays green.

## Rules of the program

- One sprint = one PR = one merge to `main` with a Conventional Commit subject.
- Every sprint closes with the full gate: `cargo xtask ci` exits 0 and writes the JSON
  report `artifacts/m1/sprint-<NN>.json` (`cargo xtask ci --report <path>`).
- A gate that cannot run is FAIL, never SKIP. Gates for crates that do not exist yet are
  added by the sprint that creates the crate (marked in the table below).
- Strict sequence: no sprint starts before the previous one is green. Inside a sprint up
  to 3 read-only children may run in parallel; writes to the repo are sequential.
- Tickets live in `sprint-planning/sprint-<NN>-<priority>-<slug>/sprint.md`; the M0 index
  stays `sprint-planning/sprint-overview.md`, M1 statuses live here.
- The orchestrator (Hermes) owns the plan, the delegation and the gate; child agents get
  complete context and never expand the sprint scope.

## Sprints

| Sprint | Title | Crates | Checkpoint (binary pass) | Gate additions |
|---|---|---|---|---|
| 11 | feat(build): app graph + route codegen | ayas-build, ayas-cli | `ayas new hello` + `ayas dev` serves through generated `app/` routes (layout, not_found) | none | ✅ Complete, commit a34710f |
| 12 | feat(assets): public manifest + static serving | ayas-assets, ayas-server, ayas-build, ayas-cli | `public/` files hashed into `.ayas/public/assets` and served; manifest JSON | none | ✅ Complete, commit 22fe72f |
| 13 | feat(macros): `#[island]` + SSR markers | ayas-macros, ayas-core, ayas-render-ssr | SSR HTML of an island has `ayas-island` wrapper, props JSON and `ayas-slot` markers | none | ✅ Complete, commit 4a77697 |
| 14 | feat(render-dom): hydration + wasm islands | ayas-render-dom, ayas-build, ayas-cli, ayas | `ayas dev`/`ayas build` produce `.ayas/public/islands.js` + wasm; hydration patcher passes host fake-DOM tests | ISLANDS | ✅ Complete, commit 6cfffdc |
| 15 | feat(server): `#[server]` fns + body + request cache | ayas-macros, ayas-server, ayas | POST `/__ayas/fn/<name>` JSON endpoint; wasm client stub; per-request memo | none | ✅ Complete, commit bfbe862 |
| 16 | feat(build): static export (SSG) | ayas, ayas-build, ayas-cli | `ayas build` writes `.ayas/static/**/index.html` for static routes | none | ✅ Complete, commit 3b2a3c7 |
| 17 | feat(cli): blog template | ayas-cli | `ayas new blog --template blog` + `ayas dev` serves home (static), about (static) and post (island + server fn) | CLI (extended) | ✅ Complete, commit 860d7f5 |
| 18 | docs + M1 close | docs | full gate green, M1 report, README/CHANGELOG/decisions | none | ✅ Complete, commit 8269cb1 |

## Exit criterion for M1

- `cargo xtask ci` green on `main` (reports `artifacts/m1/sprint-11.json` to `sprint-18.json`).
- `ayas new blog --template blog && ayas dev` serves 3 pages: home and about are static
  (exported by `ayas build`), a post page renders with an island and calls a server function.
- `ayas build` produces the static HTML export and the island wasm bundle.
- Browser check: the island hydrates and updates after a click; the server function
  round-trip works from the island.

## Limits carried into M1

- crates.io name reservation still needs the owner's token (does not block sprints).
- `AGENTS.md` creation still needs owner approval (protected file).
- M0 `ayas.toml` template config; M1 adds nothing that breaks M0 projects.
- `loading.rs`, `error.rs`, `middleware.rs` and `route.rs` (API routes) are M2; the
  generator errors clearly when a `route.rs` is present.
