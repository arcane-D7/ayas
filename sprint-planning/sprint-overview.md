# Ayas sprint overview

Source: `docs/architecture-review-01.md` section 5 (M0 plan, 10 PRs). Program rules and
the checkpoint definition: `sprint-planning/PLAN.md`.

## Sprint summary

| # | Priority | Focus | Tickets | Effort | Status | Doc |
|---|---|---|---|---|---|---|
| 01 | P0 | Workspace bootstrap, xtask, CI | 6 | M | ✅ Complete, commit 2f530a5 | `sprint-01-p0-workspace-bootstrap/sprint.md` |
| 02 | P0 | HTML + ARIA schema generator | 4 | M | ✅ Complete, commit 70dd3ed | `sprint-02-p0-elements-schema/sprint.md` |
| 03 | P0 | Signals, scopes, memos | 4 | M | ✅ Complete, commit 308d1de | `sprint-03-p0-reactive-signals/sprint.md` |
| 04 | P0 | Node IR, attrs, events, a11y node | 4 | M | ✅ Complete, commit 00f05d6 | `sprint-04-p0-core-node-ir/sprint.md` |
| 05 | P0 | `rsx!` parser + schema errors | 5 | M | ✅ Complete, commit fcf13b0 | `sprint-05-p0-macros-rsx/sprint.md` |
| 06 | P0 | SSR renderer + escaping | 5 | M | ✅ Complete, commit 24e1162 | `sprint-06-p0-render-ssr/sprint.md` |
| 07 | P0 | File routes + typed paths | 5 | M | ✅ Complete, commit 9c05c62 | `sprint-07-p0-router/sprint.md` |
| 08 | P0 | Theme + utility grammar v0 | 4 | M | ✅ Complete, commit fc46c7e | `sprint-08-p0-style-utility-grammar/sprint.md` |
| 09 | P0 | Axum facade + SSR dispatch | 5 | M | ✅ Complete, commit 5a15605 | `sprint-09-p0-server-facade/sprint.md` |
| 10 | P0 | `ayas new` / `dev` / `build` + hello template | 6 | M | ✅ Complete, commit fb85b57 | `sprint-10-p0-cli-hello/sprint.md` |

Status legend: ⏳ Planned, 🔄 Active, ✅ Complete, commit `<hash>`, ⏹️ Archived.

## Coverage of the M0 review plan

| Review PR | Sprint | Title |
|---|---|---|
| 1 | 01 | workspace bootstrap + xtask + ci |
| 2 | 02 | elements: html + aria schema generator |
| 3 | 03 | reactive: signals, scopes, memos |
| 4 | 04 | core: Node IR, attrs, events, a11y node |
| 5 | 05 | macros: rsx! parser + schema errors |
| 6 | 06 | render-ssr: Html renderer + escaping |
| 7 | 07 | router: file routes + typed paths |
| 8 | 08 | style: theme + utility grammar v0 |
| 9 | 09 | server: axum facade + SSR dispatch |
| 10 | 10 | cli: ayas new / dev / build |

## Execution order

01 -> 02 -> 03 -> 04 -> 05 -> 06 -> 07 -> 08 -> 09 -> 10. Each sprint depends on the
previous one only; no sprint is skipped.

## Expected outcome (M0 exit)

- `cargo xtask ci` green with the ten gates of the dev charter.
- `ayas new hello && ayas dev` serves styled HTML.
- Checkpoint artifacts `artifacts/m0/sprint-01.json` to `sprint-10.json`.
