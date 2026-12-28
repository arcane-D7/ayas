# Ayas M3 program plan

Goal (PRD section 12, M3 slim build & DX, plus the PPR carry-over from M2): PPR
streaming (Suspense shell + holes), a slim dev build with a content-addressed cache,
`ayas doctor`/`ayas clean` budgets, watcher + HMR (CSS, views/islands, server restart)
with an error overlay, and the read-only agent surface (`ayas agent init`, dev MCP
endpoint, `ayas mcp` stdio bridge, audit log).

## Rules of the program

- One sprint = one PR or one merge to `main` with a Conventional Commit subject.
- Every sprint closes with the full gate: `cargo xtask ci` exits 0 and writes the JSON
  report `artifacts/m3/sprint-<NN>.json`.
- A gate that cannot run is FAIL, never SKIP.
- Strict sequence: no sprint starts before the previous one is green.
- Orchestrator model (owner rule, 2026-12-27): Hermes plans the tickets, dispatches the
  implementation to subagent batches (max 3 parallel, same-repo writes sequential) with
  complete context, reviews the diffs and runs the gate. Implementation code is written by
  subagents, not by the orchestrator.
- Tickets live in `sprint-planning/sprint-<NN>-<priority>-<slug>/sprint.md`.

## Sprints

| Sprint | Title | Crates | Checkpoint (binary pass) | Status |
|---|---|---|---|---|
| 29 | feat(render): Suspense PPR core | ayas-core, ayas-macros, ayas-render-ssr, ayas-render-dom | `Node::suspense`, rsx `<Suspense fallback>`, `render_stream`/`render_shell`/`hole_swap_chunk` tests | ✅ Complete, commit 29750e3 |
| 30 | feat(server): PPR route mode + shell export | ayas-server, ayas-build, ayas-cli, ayas | `PPR` marker -> `page_ppr` streaming response, shell in `.ayas/static`, island in hole hydrated, CLI gate PPR scenario | ✅ Complete, commit 5205d18 |
| 31 | feat(dev): ayas-dev watcher + dev lock + slim profile | ayas-dev, ayas-cli | notify watcher with debounce, `.ayas/dev/lock`, dev profile debug=0, app restart on change | ✅ Complete, commit 4e4aaf8 |
| 32 | feat(dev): HMR proxy + WebSocket + CSS/views/server reload | ayas-dev, ayas-cli, ayas-build | dev proxy serves app, injects HMR client, CSS swap, island rebuild message, server restart; HMR latency recorded | ✅ Complete, commit 478d035 |
| 33 | feat(dev): error overlay + rustc JSON diagnostics | ayas-dev, ayas-cli | compile errors become overlay page + `get_errors` data; fix restores the app; CLI gate break/fix test | ✅ Complete, commit 962d633 |
| 34 | feat(build): doctor, clean, budgets, build report | ayas-dev, ayas-cli | `ayas doctor [--json] [--why]` disk table/top crates/budget warning, `ayas clean --all/--older-than/--cache`, `ayas build --report json` | ✅ Complete, commit 035fc29 |
| 35 | feat(build): CAS cache and cache integration | ayas-build, ayas-dev, ayas-cli | content-addressed `~/.ayas/cache` store + quota pruning, CSS and islands cache hits, gate second build reports hit, doctor shows cache | ✅ Complete, commit 2e6b45c |
| 36 | feat(agent): dev MCP endpoint, token, audit, agent init/log | ayas-mcp, ayas-dev, ayas-cli | loopback `/__ayas/mcp` bearer + Host/Origin checks, read-only tools, `.ayas/agent/audit.jsonl`, `ayas agent init|status|log` | 🔄 Planned |
| 37 | feat(agent): `ayas mcp` stdio bridge + docs | ayas-mcp, ayas-cli | stdio JSON-RPC initialize/tools/list/tools/call, `ayas_index`/`ayas_call`/`ayas_docs`, discovers `.ayas/dev/lock`, `ayas docs [topic]`/`ayas explain` | ✅ Complete, commit 8b2ee9c |
| 38 | docs + M3 exit + benchmarks | docs | all reports green, agent reads errors and routes over MCP, HMR under 1 s, doctor output, README/PLAN-M3 complete | ✅ Complete, commit 112433d |

## Exit criterion for M3

- `cargo xtask ci` green on `main` with reports `artifacts/m3/sprint-29.json` to
  `sprint-38.json`.
- PPR demo: a PPR page serves the shell first and fills a Suspense hole in the streamed
  response; `ayas build` writes the shell to `.ayas/static`; an island inside the hole
  hydrates.
- `ayas dev` rebuilds on change with CSS hot swap and view/server reload; compile errors
  show the HTML overlay; measured HMR round trip under 1 s in the CLI gate.
- `ayas doctor` reports the project disk breakdown with budget warnings; `ayas clean`
  policies work; the content-addressed cache records hits and enforces its quota.
- An agent listing and calling read-only tools over MCP (`ayas mcp` stdio and the dev
  `/__ayas/mcp` endpoint with bearer token) reads compilation errors and routes; every
  call is appended to `.ayas/agent/audit.jsonl`.

## Limits carried into M3

- Handlers stay synchronous (no async handler functions yet); PPR hole closures in M3 are
  evaluated during the request before the streamed chunks are sent (chunked shell + hole
  swap + build-time shell export); async data holes await the async renderer milestone.
- HMR reloads the island module/browser page for view changes (no fine-grained signal
  state preservation yet); server code restarts the app process.
- MCP is loopback-only HTTP + stdio in v1; no remote transport, no shell/URL tools.
