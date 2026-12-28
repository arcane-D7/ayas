# Sprint 37: P0 `ayas mcp` stdio bridge and bundled docs

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Stdio MCP bridge, docs and explain |
| **Sprint Goal** | `ayas mcp` is a stdio JSON-RPC MCP server with `ayas_index`, `ayas_call` and `ayas_docs` that discovers the dev server through `.ayas/dev/lock` and forwards to `/__ayas/mcp` with the bearer token; `ayas docs [topic]` and `ayas explain <code>` read the Markdown bundled with the crate |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Agent / CLI |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` FR-A2, FR-A7; `sprint-planning/PLAN-M3.md` |
| **Depends On** | Sprint 36 (HTTP MCP endpoint, token, audit) |
| **Status** | ✅ Complete, commit 8b2ee9c |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-37.json`.

## Tickets

### S37-001: `ayas mcp` stdio bridge

| Field | Value |
| --- | --- |
| **Ticket ID** | S37-001 |
| **Title** | `ayas_mcp::stdio`: line-delimited JSON-RPC loop; tools `ayas_index`, `ayas_call`, `ayas_docs`; lock/token discovery of the dev server; HTTP forwarding client |
| **Priority** | P0 |
| **Type** | Agent |
| **Effective Effort** | M |
| **Source Finding** | FR-A2, FR-A8 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-mcp::client`: loopback HTTP POST JSON helper over `std::net::TcpStream` (Host, Authorization Bearer, Connection: close, Content-Length) with Content-Length/chunked body decoding; unit test against a small local listener.
- [x] `ayas-mcp::stdio::run(cwd, reader, writer)` handles JSON-RPC lines: `initialize`, `ping`, `notifications/*` (no response), `tools/list` (ayas_index, ayas_call, ayas_docs with descriptions/schemas), `tools/call`; unknown method -32601, invalid JSON -32700; logs only to stderr (stdout carries responses only).
- [x] Tools: `ayas_index` -> `{dev_running, lock: {host, port, hmr_port, mcp_port, pid} | null, tools: [10 forwarded tool names + own], token_present}`; `ayas_call` args `{tool, arguments}` -> forwards `tools/call` to `http://127.0.0.1:<mcp_port>/__ayas/mcp` with Host `127.0.0.1:<mcp_port>` and `Authorization: Bearer <token from .ayas/agent/token>` and returns the dev result text (when dev is not running or lock/token missing -> tool result `isError: true` with a clear message telling the user to run `ayas dev`); `ayas_docs` args `{topic?}` -> bundled Markdown text.
- [x] Unit tests: pure handle_line with temp dir (no dev): initialize, tools/list names, ayas_index reports dev_running false, ayas_call without lock returns isError; client forwarding test; docs topic returning content.

### S37-002: Bundled docs and `ayas explain`

| Field | Value |
| --- | --- |
| **Ticket ID** | S37-002 |
| **Title** | `ayas docs [topic]` and `ayas explain <code>`: Markdown bundled with `include_str!`; topic list (overview, cli, routing, cache, dev, agent); code catalog (`AYAS-BUILD-*`, `AYAS-CACHE-*`, rustc codes like E0308/E0425/E0599/E0603) |
| **Priority** | P0 |
| **Type** | CLI / Docs |
| **Effective Effort** | S |
| **Source Finding** | FR-A7 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-mcp/src/docs.rs` bundles Markdown files under `crates/ayas-mcp/docs/` (overview, cli, routing, cache, dev, agent; English, no em dash): `topics() -> &[&str]`, `topic(name) -> Option<&'static str>`, `all() -> String`; `explain(code) -> Option<Explain { code, cause, fixes, learn_more }>` with at least `AYAS-BUILD-EMPTYAPI`, `AYAS-BUILD-PPR-DYNAMIC` (or PPR-related), `AYAS-CACHE-KEY`, plus rustc E0308, E0425, E0599, E0603 entries (cause, two labelled fixes, learn more URL); unknown code -> None.
- [x] CLI `ayas docs [topic]`: no topic prints the topic list with one-line descriptions; topic prints the Markdown; unknown topic lists valid topics and exits 1. `ayas explain <code>`: prints code, cause, fixes list, `Learn more: <url>`; unknown prints a clear error and exits 1.
- [x] Usage lines updated (`docs [topic]`, `explain <code>`, `mcp`); unit tests for topics, unknown topic, explain known/unknown.
- [x] Docs content matches the real CLI surface of M3 (doctor, clean, dev HMR, build report, PRR/PPR, cache, agent commands, MCP tools).

### S37-003: CLI gate stdio MCP and docs checks

| Field | Value |
| --- | --- |
| **Ticket ID** | S37-003 |
| **Title** | Hello CLI scenario spawns `ayas mcp`, runs initialize/tools/list/ayas_index/ayas_call get_routes against the running dev server, kills it; runs `ayas docs overview` and `ayas agent init` then checks AGENTS.md/.mcp.json |
| **Priority** | P0 |
| **Type** | Tests / DevOps |
| **Effective Effort** | M |
| **Source Finding** | M3 exit (agent reads errors and routes over MCP) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] New `xtask/src/smoke_mcp_stdio.rs`: spawns `target/debug/ayas mcp` with cwd = hello project and piped stdio; writes JSON lines: initialize id 1, tools/list id 2, tools/call ayas_index id 3, tools/call ayas_call `{tool: "get_routes", arguments: {}}` id 4; reads response lines with a helper (kill child on timeout); asserts names and that the get_routes response text contains a route path; returns line `mcp stdio: index + forwarded get_routes ok`.
- [x] Wired into hello scenario while dev is running (before stop_dev); after stop_dev run `ayas agent init` in the project and assert `AGENTS.md` contains the BEGIN/END markers and `.mcp.json` contains `"ayas"` and `"mcp"`; run `ayas docs overview` and assert non-empty output. Lines appended to scenario output; `cli_smoke.rs` <= 600 lines.
- [x] Full gate run in the subagent (`cargo xtask ci --report /tmp/sprint-37-retry.json`) passes; report new gate lines and exit status.

### S37-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S37-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-37.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-37.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(agent): ayas mcp stdio bridge and bundled docs (p0)

- S37-001: ayas mcp stdio bridge
- S37-002: ayas docs and explain
- S37-003: CLI gate stdio MCP and docs checks
- S37-004: gate report artifacts/m3/sprint-37.json"
```
