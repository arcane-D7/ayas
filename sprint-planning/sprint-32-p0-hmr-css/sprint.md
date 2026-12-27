# Sprint 32: P0 HMR server, CSS hot swap and view reload

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | HMR transport and CSS hot swap |
| **Sprint Goal** | `ayas-dev` runs a loopback HMR WebSocket server with a browser client script; dev HTML gets the script injected through `AYAS_DEV_HMR_URL`; CSS-only changes regenerate `style.css` and broadcast `css` without restarting the app; other changes rebuild/restart and broadcast `reload`; CLI gate verifies injected script, HMR endpoint and CSS round trip under 1 s |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Dev / HMR |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` FR-D1/D2, 7.7; `sprint-planning/PLAN-M3.md` |
| **Depends On** | Sprint 31 (`ayas-dev` dev loop, watcher, lock) |
| **Status** | ✅ Complete, commit 478d035 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-32.json`.

## Tickets

### S32-001: HMR server and browser client

| Field | Value |
| --- | --- |
| **Ticket ID** | S32-001 |
| **Title** | `ayas-dev::hmr`: loopback axum server on `127.0.0.1:0` with `GET /__ayas/hmr.js` and WebSocket `/__ayas/hmr`, broadcast of JSON messages `{"type":"css"|"reload"|"error"|"ok"}` |
| **Priority** | P0 |
| **Type** | Dev / HMR |
| **Effective Effort** | M |
| **Source Finding** | FR-D2; M3 plan row 32 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `HmrHandle` starts a background thread with a tokio runtime serving the HMR server; reports its `port`; `broadcast_css()`, `broadcast_reload()`, `broadcast_error(...)` and `broadcast_ok()` send JSON strings on a tokio broadcast channel (no unwrap in lib); dropping the handle stops the server (shutdown signal) and joins the thread.
- [x] `/__ayas/hmr` upgrades to a WebSocket (axum ws), sends `{"type":"connected"}` on connect, forwards every broadcast message; lagged receivers continue with the newest event.
- [x] `/__ayas/hmr.js` serves a JS client (content-type application/javascript): derives the WS origin from `document.currentScript.src`, reconnects on close (short delay), on `css` busts every `link[rel="stylesheet"]` href query (`hmr=<Date.now()>`), on `reload` calls `location.reload()`, on `error`/`ok` creates/removes a placeholder overlay element (`id="ayas-overlay"`) with the message (full overlay UI lands in sprint 33).
- [x] Tests (tokio-tungstenite dev-dependency or a raw WS handshake): GET hmr.js contains `WebSocket`, `/__ayas/hmr`; WS client receives `connected`, then after `broadcast_css()` receives `{"type":"css"}`; broadcast_reload delivers `{"type":"reload"}`.

### S32-002: Dev HTML injection through `AYAS_DEV_HMR_URL`

| Field | Value |
| --- | --- |
| **Ticket ID** | S32-002 |
| **Title** | `ayas-server`: when env `AYAS_DEV_HMR_URL` is set at `Server::new`, HTML responses (page, not_found, PPR shell) get `<script src="<url>/__ayas/hmr.js"></script>` before `</body>` |
| **Priority** | P0 |
| **Type** | Server |
| **Effective Effort** | S |
| **Source Finding** | FR-D2; 7.7 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas_server::dev` (or `ppr.rs` helper to keep files <=600 lines): `pub fn inject_hmr_script(html: &str, url: &str) -> String` inserts the script tag before the last `</body>` (case-insensitive) or appends it when absent; no injection twice when already present.
- [x] `Server::new` reads `AYAS_DEV_HMR_URL`; injections apply to page responses, 404 HTML pages and PPR shell output (not to static files, JSON, SSE, WS; HEAD bodies stay empty).
- [x] Tests: unit test for inject_hmr_script; server test constructs a server with an injected URL through a test-only constructor or field (do not mutate process env in tests since edition 2024 env mutation is unsafe) and asserts the page HTML ends with the script tag before `</body>`; without URL output unchanged.
- [x] Dev loop (`ayas-dev/src/dev.rs`): start the HMR server before the first build, pass `AYAS_DEV_HMR_URL=http://127.0.0.1:<hmr_port>` to the app child, add `hmr_port` to `.ayas/dev/lock`; stop HMR cleanly on exit.

### S32-003: CSS fast path + reload broadcast in the dev loop

| Field | Value |
| --- | --- |
| **Ticket ID** | S32-003 |
| **Title** | Watched CSS change -> regenerate CSS only, broadcast `css` (no app restart); other changes -> prepare/build/restart and broadcast `reload` |
| **Priority** | P0 |
| **Type** | Dev / HMR |
| **Effective Effort** | M |
| **Source Finding** | FR-D2, 7.7; M3 exit (HMR < 1 s) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Event classification: a change whose path is the configured css file (or `.css` under the css parent) triggers `css::generate` only and `broadcast_css()`; no cargo build, no app restart.
- [x] Any other change runs the existing prepare + build + restart path; on success `broadcast_reload()`; on failure logs `build failed: ...` and continues watching (no reload broadcast on failure).
- [x] The dev loop stays responsive (watcher thread separate from rebuild); debounce still coalesces bursts.
- [x] Unit/integration test: with a temp project, a css change reaches the css-only path (prepare not called / app not restarted; use an observable counter or test hook) and the HMR channel receives `css`.

### S32-004: CLI gate HMR checks and CSS latency

| Field | Value |
| --- | --- |
| **Ticket ID** | S32-004 |
| **Title** | Hello dev scenario asserts injected HMR script, hmr endpoint and measures a CSS hot-swap round trip (< 1000 ms, printed line) |
| **Priority** | P0 |
| **Type** | Tests / DevOps |
| **Effective Effort** | M |
| **Source Finding** | M3 exit (HMR < 1 s) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] CLI gate hello scenario: `.ayas/dev/lock` has `hmr_port` > 0; GET `/` HTML contains `:hmr_port/__ayas/hmr.js`; GET `http://127.0.0.1:<hmr_port>/__ayas/hmr.js` returns JS containing `WebSocket`.
- [x] CSS round trip: read the hello `theme.css`, replace the first `#rrggbb` literal with a different value, write it, poll GET `/style.css` until the new value appears, measure elapsed; assert `< 1000 ms` and print a summary line like `css hmr round trip: N ms`.
- [x] Put new helpers in a separate xtask module (`smoke_hmr.rs` or similar) to keep `cli_smoke.rs` <= 600 lines; existing hello/blog/todo checks still pass.
- [x] Full gate passes in the subagent run before returning (`cargo xtask ci --report /tmp/sprint-32-retry.json`).

### S32-005: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S32-005 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-32.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-32.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(dev): HMR server, CSS hot swap and reload (p0)

- S32-001: HMR server and browser client
- S32-002: dev HTML injection via AYAS_DEV_HMR_URL
- S32-003: CSS fast path and reload broadcast
- S32-004: CLI gate HMR checks and CSS latency
- S32-005: gate report artifacts/m3/sprint-32.json"
```
