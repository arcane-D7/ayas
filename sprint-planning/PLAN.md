# Ayas M0 program plan

Goal (PRD section 12): `ayas new hello && ayas dev` serves styled HTML (SSR) with `rsx!` and
Tailwind-like classes, and `cargo xtask ci` is green. Source of scope:
`docs/architecture-review-01.md` section 5 (10 PRs, in order).

## Rules of the program

- One sprint = one PR = one merge to `main` with a Conventional Commit subject.
- Every sprint closes with the full gate: `cargo xtask ci` exits 0 and writes the JSON
  report `artifacts/m0/sprint-<NN>.json` (`cargo xtask ci --report <path>`).
- A gate that cannot run is FAIL, never SKIP. Gates for crates that do not exist yet are
  added by the sprint that creates the crate (marked in the table below).
- Strict sequence: no sprint starts before the previous one is green. Inside a sprint up
  to 3 read-only children may run in parallel; writes to the repo are sequential.
- Tickets live in `sprint-planning/sprint-<NN>-<priority>-<slug>/sprint.md`; the index is
  `sprint-planning/sprint-overview.md`.
- The orchestrator (Hermes) owns the plan, the delegation and the gate; child agents get
  complete context and never expand the sprint scope.

## Sprints

| Sprint | Review PR | Title | Crates | Checkpoint (binary pass) | Gate additions |
|---|---|---|---|---|---|
| 01 | 1 | chore: workspace bootstrap + xtask + ci | root, xtask | `cargo xtask ci` exit 0 in a fresh clone | FMT, CLIPPY, TEST, DEPS, SIZE, DENY, DOC |
| 02 | 2 | feat(elements): html + aria schema generator | ayas-elements | `cargo xtask ci` exit 0 with schema tests | SCHEMA |
| 03 | 3 | feat(reactive): signals, scopes, memos | ayas-reactive | `cargo xtask ci` exit 0 | none |
| 04 | 4 | feat(core): Node IR, attrs, events, a11y node | ayas-core | `cargo xtask ci` exit 0 with a11y snapshots | SNAP |
| 05 | 5 | feat(macros): rsx! parser + schema errors | ayas-macros | `cargo xtask ci` exit 0 with trybuild snapshots | none |
| 06 | 6 | feat(render-ssr): Html renderer + escaping | ayas-render-ssr | `cargo xtask ci` exit 0 with insta snapshots | WASM |
| 07 | 7 | feat(router): file routes + typed paths | ayas-router | `cargo xtask ci` exit 0 with the `app/` fixture | none |
| 08 | 8 | feat(style): theme + utility grammar v0 | ayas-style | `cargo xtask ci` exit 0 with golden fixtures | none |
| 09 | 9 | feat(server): axum facade + SSR dispatch | ayas-server | `cargo xtask ci` exit 0 with tower integration test | none |
| 10 | 10 | feat(cli): ayas new / dev / build | ayas-cli, ayas | `ayas new hello && ayas dev` serves styled HTML | CLI smoke |

## Blocked items

- crates.io name reservation: needs the owner's token, then `tools/reserve-crates.sh`
  (26 names). Does not block sprint 01.
- Repo `AGENTS.md`: creation pending owner approval (protected file).

## Exit criterion for M0

- `cargo xtask ci` green on `main`.
- `ayas new hello` + `ayas dev` serves an SSR page with Tailwind-like classes.
- `artifacts/m0/sprint-01.json` to `sprint-10.json` present in the repo history.
