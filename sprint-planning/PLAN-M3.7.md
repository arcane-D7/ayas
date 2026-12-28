# PLAN-M3.7: Pre-M4 contracts and remaining feasible limits

Status: active (started 2026-12-28). Scope: finish everything feasible before M4 native:
cross-target event/input contract, native style lowering, opt-in island state
persistence for HMR, and async PPR data holes. Server hot state and web worker compute
offload stay out (not feasible with a recompiled Rust server / needed only later).

## Rules

- One sprint = one commit (`feat(...)`/`fix(...)`) plus docs commit
  `docs(sprint-NN): record completion hash`, push to `main`.
- Every sprint closes with `cargo xtask ci --report artifacts/m37/sprint-NN.json` green
  (12 gates). A gate that cannot run is FAIL, never SKIP.
- 100% of tickets per sprint; orchestrator writes tickets, dispatches one writer
  subagent per sprint, reviews, runs the full gate and commits.
- English only in repo text; no em/en dash; files <= 600 lines; tests for every
  behaviour change; existing templates and the CLI gate stay green.

## Sprints

| Sprint | Name | Type | Exit evidence | Status |
| --- | --- | --- | --- | --- |
| 51 | Event payloads, input, keyboard and focus | feat | `EventPayload` (input, key with modifiers, pointer, focus, composition) in `ayas-core`; `Dom::add_listener` passes `&Event`; `WebDom` fills payloads from web-sys events; binder forwards payload inside the runtime batch; tests | ✅ Complete, commit 270b23c |
| 52 | Native style lowering | feat | class + design tokens -> `Style` struct subset (spacing, color, radius, typography, flex basics, unsupported-class diagnostics) in `ayas-style`, documented as the FR-C6 contract for `ayas-scene` | ✅ Complete, commit ece7881 |
| 53 | Island state persistence for HMR | feat | opt-in persisted state in islands (`sessionStorage` on wasm) restores across HMR reloads; documented API, tests | ✅ Complete, commit fa70212 |
| 54 | Async PPR data holes | feat | shell streams first with fallbacks; hole futures (Send HTML) resolve concurrently, swap chunks arrive as data resolves with timeout/error contract; router API, tests, blog/todo gate stay green | ✅ Complete, commit 9055254 |
| 55 | M3.7 close | docs | README/ADR/measurements, all reports green, plan complete | ✅ Complete, commit 56ec5bc |

## Exit criterion

`artifacts/m37/sprint-51.json` to `sprint-55.json` all green; island input events carry
payloads in web; native style lowering exists and is tested; persisted island signals
survive reload; async PPR shell-first streaming proven by an integration test; browser
and CLI gate still green.

## Explicitly out (not feasible / later)

- Server hot state across recompiled process restarts.
- Web worker compute offload behind cross-origin isolation (executor seam exists).
- M4 native renderer crates (`ayas-scene`, `ayas-gpu`, `ayas-desktop`); VM system libs
  are prepared in parallel by a separate task.
