# PLAN-M3.5: Ayas hardening before M4

Status: active (started 2026-12-28). Scope: close the M3 correctness, safety and
robustness gaps found by the read-only audit before M4 native begins. Structural
limits stay for M4 (see the bottom section).

## Rules

- One sprint = one commit (`feat(...)` or `fix(...)`) plus one docs commit
  `docs(sprint-NN): record completion hash`, then `git push -q origin main`.
- Every sprint closes with `cargo xtask ci --report artifacts/m3/sprint-NN.json`
  green (12 gates). A gate that cannot run is FAIL, never SKIP.
- 100% of tickets per sprint. The orchestrator writes the tickets, dispatches one
  writer subagent per sprint, reviews the diff, runs the full gate and commits.
- English only in repo text; no em/en dash; files <= 600 lines; tests for every
  behaviour change.

## Sprints

| Sprint | Name | Type | Exit evidence | Status |
| --- | --- | --- | --- | --- |
| 39 | Dev ownership, token CSPRNG, MCP hardening | fix | overlapping dev runs refused without touching the live run's lock/token; token RNG fails closed; malformed Host/Origin, token rotation and `agent off` revocation covered by tests | ✅ Complete, commit 646c315 |
| 40 | Clean safety and cache quota | fix | clean reports and fails on partial deletion, scope of `--all` explicit and symlink-safe; CAS stores prune to quota and tests prove `bytes <= quota` | ✅ Complete, commit 04ad6ed |
| 41 | HTTP and page cache semantics | fix | HEAD suppresses bodies for static and 404; page cache key includes query string with revalidate still clearing variants; PPR error contract documented and tested | ✅ Complete, commit 774246b |
| 42 | Config and setup robustness | fix | strict ayas.toml typing and budget ordering; transactional `agent init`; design tokens read the configured CSS path | ✅ Complete, commit beee1fe |
| 43 | Request insights | feat | dev-only per-server request ring exposed at `/__ayas/insights`; MCP `get_request_insights` returns live entries; gate proves it | ✅ Complete, commit 02af6d2 |
| 44 | M3.5 close | docs | docs updated, measured evidence, full gate report, `PLAN-M3.5.md` complete | ✅ Complete, commit f4db99d |

## Exit criterion

All six reports `artifacts/m3/sprint-39.json` to `sprint-44.json` green, the audit's
nine findings closed with tests, `get_request_insights` live in dev, and the
structural items below recorded as M4 work.

## Deferred to M4 (decided 2026-12-28, read-only feasibility analysis)

- Async handlers and async PPR data holes: `NodeData::Suspense` holds a sync
  `Fn() -> Node`, `Router::page_ppr` is sync and `render_stream` evaluates holes
  eagerly after the shell plan is built. A real async path needs async handler
  traits, an async renderer or streaming sink, hole task lifecycle (ordering,
  timeout, errors) and probably async `#[server]`; at least 3 sprints. The M3 docs
  must not present the streamed response as non-blocking async data.
- State-preserving island HMR for arbitrary signals: signals live in closures with
  no registry; island names do not identify multiple instances and re-hydrating a
  root leaks listeners. A credible M4 path is an opt-in explicit snapshot/restore
  contract (per-instance id, sessionStorage before reload, restore before effects),
  1-2 sprints, or a proper dispose/re-mount runtime.
- Server code hot state: server edits restart the app process; keeping state across
  process restarts is out of scope for the web renderer and a native/M4 topic.
