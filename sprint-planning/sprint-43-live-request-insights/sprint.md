# Sprint 43: P1 Live request insights (dev-only ring + MCP tool)

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Request insights |
| **Sprint Goal** | Replace the `get_request_insights` stub with a real bounded per-server request ring in `ayas-server`, exposed only in dev at `GET /__ayas/insights` and fetched by the dev agent provider; CLI gate proves live entries |
| **Duration Estimate** | ~1 day |
| **Priority** | P1 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | M3 limit (request insights stub); M3.5 feasibility item 3 |
| **Depends On** | Sprints 33, 36, 37 |
| **Status** | ✅ Complete, commit 02af6d2 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-43.json`.

## Tickets

### S43-001: Per-server request insights ring and dev-only endpoint

| Field | Value |
| --- | --- |
| **Ticket ID** | S43-001 |
| **Title** | `ayas-server`: bounded per-`Server` request ring (method, path, status, duration_ms, time_ms), enabled via builder or `AYAS_DEV_HMR_URL`; `GET /__ayas/insights` JSON only when enabled; `/__ayas/*` excluded and not recorded |
| **Priority** | P1 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | Audit/feasibility: no request state; provider stub |
| **Status** | ✅ Complete, commit 02af6d2 |

#### Acceptance Criteria

- [x] New module `ayas-server/src/insights.rs` (no process-global state): capacity 200 default, `record(method, path, status, duration_ms)` and `snapshot() -> {entries, capacity, count}`; entries newest last with `time_ms` (unix epoch ms), `method`, `path`, `status`, `duration_ms`; no headers, cookies, bodies or query strings stored.
- [x] Server builder enables insights explicitly (`with_request_insights(true)` or similar) and the default serve path enables them when `AYAS_DEV_HMR_URL` is set and non-empty; disabled in production/tests by default.
- [x] Recording wraps the full request (middleware included) and stores the final status; paths starting `/__ayas/` are never recorded and `/__ayas/insights` itself is served without middleware, returned as JSON `{entries, capacity, count}` with status 200 when enabled and 404 when disabled (existing 404 path for GET).
- [x] Streaming responses (SSE/WS/PPR) record at response creation (headers/status, time to first byte) and are documented as such; HEAD is recorded with its status.
- [x] Tests `crates/ayas-server/tests/insights.rs`: enabled records GET and 404 entries; bounded ring drops oldest when over capacity (use a small capacity constructor or 205 requests); `/__ayas/insights` and `/__ayas/fn/x` not recorded; endpoint 404 when disabled; disabled server records nothing; JSON keys exact.

### S43-002: Dev provider fetches insights and gate proves it

| Field | Value |
| --- | --- |
| **Ticket ID** | S43-002 |
| **Title** | `ayas-mcp::client::get_json`; `DevAgentProvider` calls the app `/__ayas/insights` and `get_request_insights` returns `{available:true, entries, capacity}` or `{available:false, note}`; tool description and gate updated |
| **Priority** | P1 |
| **Type** | Feature / Tests |
| **Effective Effort** | M |
| **Source Finding** | Provider stub in `ayas-dev/src/agent_provider.rs` |
| **Status** | ✅ Complete, commit 02af6d2 |

#### Acceptance Criteria

- [x] `ayas-mcp/src/client.rs` gains `pub fn get_json(port: u16, host_header: &str, path: &str) -> Result<(u16, Vec<(String, String)>, String), String>` sharing the request/read helpers and timeouts with `post_json` (unit tests with local stub reading the request fully before responding; keep the S40-004 deterministic stub pattern).
- [x] `DevAgentProvider` stores the app host and port; `get_request_insights` GETs `/__ayas/insights` from the app: 200 valid JSON -> `{"available":true,"entries":[...],"capacity":N}`; connect error/timeout/non-200/invalid JSON -> `{"available":false,"note":"<short reason>"}`; never panics or blocks more than ~1s; test with a stub HTTP server and with an unreachable port.
- [x] MCP tool description for `get_request_insights` and bundled docs `crates/ayas-mcp/docs/agent.md` describe the live dev-only ring (no headers/bodies); README limits line about request insights is updated (only that wording).
- [x] Gate `xtask/src/smoke_mcp.rs`: after the app has served at least one page request (ensure a GET `/` happens in the scenario before verify_mcp), call tools/call `get_request_insights` and assert `"available":true` and an entry with `"path":"/"` and `"status":200`; append to the mcp line or a new gate line `mcp insights ok`; CLI output reflects it. Full `cargo xtask ci --report /tmp/sprint-43-retry.json` passes in the subagent.
- [x] Gate `cli_smoke.rs` <= 600 lines (helpers in smoke_mcp.rs).

### S43-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S43-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-43.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.5.md) |
| **Status** | ✅ Complete, commit 02af6d2 |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-43.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.5.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(server): live dev request insights and MCP tool (p1)

- S43-001: per-server insights ring and /__ayas/insights
- S43-002: dev provider get_request_insights and gate proof
- S43-003: gate report artifacts/m3/sprint-43.json"
```
