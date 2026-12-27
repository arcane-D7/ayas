# Sprint 22: P0 SSE streaming and WebSocket helper

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | SSE and WebSocket |
| **Sprint Goal** | `ayas_server::{SseEvent, SseSender, Sse, sse_channel}` streams `text/event-stream` bodies from a channel; `Router::ws(pattern, handler)` upgrades requests and exposes a small `WsSocket`/`WsMessage` API hiding axum |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Server |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` 6 FR-S5, 7.2 (streaming); `sprint-planning/PLAN-M2.md` |
| **Depends On** | Sprint 21 (dispatch refactor) |
| **Status** | ✅ Complete, commit 86f2a88 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m2/sprint-22.json`.

## Tickets

### S22-001: SSE channel and streaming body

| Field | Value |
| --- | --- |
| **Ticket ID** | S22-001 |
| **Title** | `SseEvent` (`data`, optional `event`, multi-line data frames), `SseSender` (try_send), `Sse` -> `Response<Body>` streamed via `tokio::sync::mpsc` + `tokio_stream::ReceiverStream` |
| **Priority** | P0 |
| **Type** | Server |
| **Estimated Effort** | M |
| **Source Finding** | FR-S5; M2 plan row 22 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `sse_channel(capacity) -> (SseSender, Sse)`; `SseSender: Clone + Send + Sync`, `send(&self, event) -> bool` uses `try_send` and returns false when full/closed.
- [x] `SseEvent::new(data)` defaults no event name; `.event("name")` sets it; frames are `data: <line>\n` per line plus `event: <name>\n` when set and a blank line at the end (split multiline data on `\n`).
- [x] `Sse::into_response(self) -> Response<Body>` sets 200, `content-type: text/event-stream`, `cache-control: no-cache`, and a streaming body (axum `Body::from_stream` behind our `Body`, axum types stay private). Stream ends when all senders are dropped.
- [x] Dependencies: tokio feature `sync`, `tokio-stream` (sync feature), axum feature `ws` (needed by S22-002). `cargo deny check` passes; no axum types in public API.
- [x] Test: channel with two events (one named), drop sender, route returns `sse.into_response()`, `Server::handle` GET returns 200, content-type, body contains both frames exactly.

### S22-002: WebSocket route helper

| Field | Value |
| --- | --- |
| **Ticket ID** | S22-002 |
| **Title** | `Router::ws(pattern, handler)`, `WsSocket` (`recv`, `send_text`, `send_binary`, `close`), `WsMessage`, `WsError`; upgrade handled inside dispatch |
| **Priority** | P0 |
| **Type** | Server |
| **Estimated Effort** | M |
| **Source Finding** | FR-S5; M2 plan row 22 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Public API: `Router::ws(pattern: &str, handler: impl Fn(&RequestContext, WsSocket) -> WsFuture + Send + Sync + 'static) -> Self` with `pub type WsFuture = Pin<Box<dyn Future<Output = ()> + Send + 'static>>`; `WsSocket` async `recv(&mut self) -> Option<WsMessage>`, `send_text(&mut self, text: &str) -> Result<(), WsError>`, `send_binary(&mut self, bytes: &[u8]) -> Result<(), WsError>`, `close(&mut self) -> Result<(), WsError>`; `WsMessage::{Text(String), Binary(Vec<u8>), Close}`.
- [x] Dispatch matches GET entries registered with `ws`; the upgrade uses axum's `WebSocketUpgrade` inside ayas-server (no axum type in the public API); non-upgrade requests receive 400 with a plain-text message; websocket routes bypass the sync middleware chain in M2 (documented in README).
- [x] RFC 6455 upgrade runs the user handler future on the connection; `WsSocket` wraps the axum socket.
- [x] Integration test with a real socket: bind `127.0.0.1:0` by picking a free port, `Server::serve`, connect with `tokio-tungstenite` (dev-dependency), send Text("hi"), expect Text("echo: hi") from an echo handler, then close. Also test a normal GET to the ws path without upgrade headers -> 400.
- [x] Facade re-exports `Sse, SseEvent, SseSender, sse_channel, WsFuture, WsMessage, WsSocket, WsError` under `ssr`; prelude adds `SseEvent`, `sse_channel`, `WsMessage`.

### S22-003: Keep files under the 600-line limit

| Field | Value |
| --- | --- |
| **Ticket ID** | S22-003 |
| **Title** | Split `ayas-server` modules if `server.rs` would exceed 600 lines (for example move dispatch into `dispatch.rs` or SSE/WS into their own files) |
| **Priority** | P0 |
| **Type** | Refactor |
| **Estimated Effort** | S |
| **Source Finding** | Charter D-10 (600-line limit, gate SIZE) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --quick` prints PASS SIZE (no hand-written file over 600 lines); all server tests stay green.

### S22-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S22-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m2/sprint-22.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M2.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m2/sprint-22.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M2.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(server): SSE + WebSocket helpers (p0)

- S22-001: SSE channel and streaming body
- S22-002: Router::ws and WsSocket
- S22-003: server module split under the size limit
- S22-004: gate report artifacts/m2/sprint-22.json"
```
