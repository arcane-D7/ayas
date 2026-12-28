# Sprint 36: P0 Dev MCP endpoint, token, audit and agent CLI

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Read-only agent surface |
| **Sprint Goal** | New `ayas-mcp` crate: JSON-RPC/Streamable-HTTP MCP endpoint mounted on the dev HMR server at `/__ayas/mcp` with per-run bearer token in `.ayas/agent/token` (0600), Host/Origin checks, read-only tools, audit JSONL; `ayas agent init|status|log|off`; CLI gate reads routes and build errors through MCP |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Agent |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` FR-A1..A8; `sprint-planning/PLAN-M3.md` |
| **Depends On** | Sprint 33 (diagnostics/HMR status), sprint 35 (cache stats) |
| **Status** | ✅ Complete, commit 0e67913 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-36.json`.

## Tickets

### S36-001: `ayas-mcp` token, audit, JSON-RPC and HTTP endpoint

| Field | Value |
| --- | --- |
| **Ticket ID** | S36-001 |
| **Title** | `ayas_mcp::{token, audit, http}`: token file 0600, JSONL audit, `AgentProvider` trait, POST `/__ayas/mcp` (initialize/ping/tools/list/tools/call) with bearer + Host/Origin checks and no CORS |
| **Priority** | P0 |
| **Type** | Agent |
| **Effective Effort** | M |
| **Source Finding** | FR-A2/A3/A4/A6/A8 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-mcp` crate (L2) deps serde, serde_json, axum (http1), sha2; doc comments and README.
- [x] `token::{write_token, read_token, remove_token}` under `.ayas/agent/token`: 64 hex chars (urandom on unix, fallback time/pid hash), file mode 0600, overwritten per dev run; read trims.
- [x] `AgentProvider` trait (`fn call(&self, tool: &str, args: &serde_json::Value) -> Result<serde_json::Value, String>`) and `http::router(provider: Arc<dyn AgentProvider>, root: PathBuf) -> axum::Router` with POST `/__ayas/mcp`:
  - Host header host part must be localhost/127.0.0.1/[::1]; Origin header, when present, must be http://localhost[:port] or http://127.0.0.1[:port] or http://[::1][:port]; violations -> 403. No access-control-* headers ever.
  - Authorization must match `Bearer <token>` where the token is read from `<root>/.ayas/agent/token` on each request (missing file or mismatch -> 401).
  - JSON-RPC 2.0: `initialize` result `{protocolVersion, capabilities:{tools:{}}, serverInfo:{name:"ayas-dev", version}}`; `ping` -> `{}`; `notifications/*` -> 202 empty; `tools/list` returns 10 read-only tools: get_errors, get_compilation_issues, compile_route, get_routes, get_logs, get_project_metadata, get_component_catalog, get_design_tokens, get_cache_state, get_request_insights each with description and object inputSchema; `tools/call` calls the provider and returns `{content:[{type:"text",text:<json>}], isError:false}` (provider Err or unknown tool -> isError true text message); unknown method -> JSON-RPC error -32601; invalid JSON -> -32700.
- [x] Every tools/call appends `.ayas/agent/audit.jsonl` line `{time, tool, args_hash, status, duration_ms}` (sha256 hex of args); `audit::read_lines(root)` helper.
- [x] Tests: token mode 0600 and roundtrip; HTTP handler (raw post helper or axum oneshot) initialize/tools list/tools call; 401 without/with wrong bearer; 403 bad Host and bad Origin; no access-control header; audit line written for ok and error; notification 202.

### S36-002: Dev provider, HMR mount, dev-loop token

| Field | Value |
| --- | --- |
| **Ticket ID** | S36-002 |
| **Title** | `ayas-dev` implements `DevAgentProvider` (routes, diagnostics, logs, tokens, cache, catalog, metadata), mounts MCP router on the HMR server, writes token + `mcp_port` in lock |
| **Priority** | P0 |
| **Type** | Dev / Agent |
| **Effective Effort** | M |
| **Source Finding** | FR-A3/A4 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `xtask/src/deps.rs` ALLOWED_SAME_LAYER adds `("ayas-dev", "ayas-mcp")` and `("ayas-cli", "ayas-mcp")`; ayas-dev depends on ayas-mcp and ayas-router (L1 edge allowed).
- [x] Dev loop writes `.ayas/agent/token` at start, removes it on Ctrl-C/exit, adds `mcp_port` (= hmr port) to `.ayas/dev/lock`; HMR handle gains `start_with_agent(root, logs, provider_factory)` (existing `start()` kept) mounting `ayas_mcp::http::router` at `/__ayas/mcp` on the same loopback listener.
- [x] `DevAgentProvider` implements the 10 tools: get_errors (HMR status errors JSON), get_compilation_issues (errors + warnings), compile_route (known route + dev state), get_routes (walk app/: page.rs/route.rs/layout.rs/middleware.rs patterns + `#[controller("..")]` prefixes as JSON array `{path, kind, file}`), get_logs (last dev log lines from a shared ring buffer recorded by the dev loop), get_project_metadata (name, app_dir, dev host/port, hmr/mcp port, cache stats), get_component_catalog (5 primitives with keyboard/data attributes), get_design_tokens (parse `--token: value;` from theme.css), get_cache_state (ayas_build::cache::stats + quota + root), get_request_insights (honest unavailable note).
- [x] Tests: provider get_routes on a temp app with page + route + controller; get_design_tokens parsing; get_logs ring; get_errors reflects set_status; HMR `start_with_agent` serves `/__ayas/mcp` with a stub provider protected by the token file (401 without token, 200 initialize with token).

### S36-003: `ayas agent init|status|log|off` and CLI gate MCP checks

| Field | Value |
| --- | --- |
| **Ticket ID** | S36-003 |
| **Title** | CLI agent commands (managed AGENTS.md block, `.mcp.json` entry, status/log/off) + gate verifies MCP auth, routes, errors during overlay and audit |
| **Priority** | P0 |
| **Type** | CLI / Tests |
| **Effective Effort** | M |
| **Source Finding** | FR-A1/A6; M3 exit (an agent reads errors and routes over MCP) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas agent init|status|log|off` in CLI usage and implementation: init writes/replaces the managed block between `<!-- BEGIN:ayas-agent-rules -->` and `<!-- END:ayas-agent-rules -->` in `AGENTS.md` (preserves surrounding text, creates file if missing), merges `mcpServers.ayas = {command: <current exe>, args: ["mcp"]}` into `.mcp.json` (keeps other entries; invalid existing JSON is an error), prints the hand-off summary; rerun is idempotent; status prints dev lock/token state and audit count; log prints audit lines or a no-calls message; off removes the token file.
- [x] `xtask/src/smoke_mcp.rs`: `verify_mcp(project, addr) -> Result<String, String>` reads lock (`mcp_port`/`hmr_port`), asserts token file exists with mode 0600 on unix, POST initialize with Bearer -> 200 serverInfo.name `ayas-dev`, tools/list contains get_errors/get_routes, tools/call get_routes -> text contains a route path, audit.jsonl contains `"tool":"get_routes"`, missing bearer -> 401; returns line `mcp: initialize, tools/list, get_routes, audit ok`. Wire into hello scenario.
- [x] `smoke_overlay::verify_overlay` also calls tools/call get_errors while the overlay is up and asserts the text contains `app/page.rs` (reads token/lock itself); appends `; mcp get_errors ok` to its line.
- [x] CLI gate full run passes (`cargo xtask ci --report /tmp/sprint-36-retry.json`); gate output includes the mcp line; `cli_smoke.rs` stays <= 600 lines (helpers live in `smoke_mcp.rs`).

### S36-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S36-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-36.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-36.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(agent): dev MCP endpoint, token, audit and agent CLI (p0)

- S36-001: ayas-mcp JSON-RPC HTTP endpoint, token, audit
- S36-002: dev provider, HMR mount, dev-loop token
- S36-003: ayas agent init/status/log/off and CLI gate MCP checks
- S36-004: gate report artifacts/m3/sprint-36.json"
```
