# Sprint 33: P0 Error overlay and rustc JSON diagnostics

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Compile error overlay |
| **Sprint Goal** | Dev builds parse `cargo --message-format=json` diagnostics into structured records; when a build fails `ayas-dev` serves an HTML overlay on the public dev address (file/line/code/message/snippet) and exposes `/__ayas/status` on the HMR server; fixing the file restores the app; the CLI gate breaks and fixes the hello template |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Dev / Overlay |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `docs/PRD.md` FR-D1, 7.7 item 6; `sprint-planning/PLAN-M3.md` |
| **Depends On** | Sprint 32 (HMR server, dev loop) |
| **Status** | ✅ Complete, commit 962d633 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-33.json`.

## Tickets

### S33-001: Rustc JSON diagnostics parser

| Field | Value |
| --- | --- |
| **Ticket ID** | S33-001 |
| **Title** | `ayas-dev::diagnostics`: parse cargo `--message-format=json` lines into `Diagnostic { level, code, message, file, line, column, snippet, rendered }`; collect errors and warnings |
| **Priority** | P0 |
| **Type** | Dev |
| **Effective Effort** | M |
| **Source Finding** | FR-D1 (rustc diagnostics via --message-format=json); FR-A4 get_errors data |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `pub struct Diagnostic` (serde Serialize/Deserialize, Clone, Debug, PartialEq) with fields: `level: String` ("error"/"warning"), `code: Option<String>` (e.g. "E0308"), `message: String`, `file: Option<String>`, `line: Option<u32>`, `column: Option<u32>`, `snippet: Option<String>` (text lines from the first span's `text` array or span label), `rendered: String` (rustc rendered text with ANSI escapes stripped).
- [x] `pub fn parse_cargo_json(lines: impl Iterator<Item = String>) -> Vec<Diagnostic>` reads JSON objects with `reason == "compiler-message"`, keeps levels `error` and `warning`, ignores non-JSON lines and other reasons; picks the first span for file/line/column/snippet.
- [x] `pub fn strip_ansi(text: &str) -> String` removes CSI escape sequences; tests with a fixture JSON line containing a spanning error (verify code/file/line/column/snippet) and a warning, plus a non-JSON line ignored.
- [x] `ayas-dev` dev builds run `cargo build --message-format=json` (stderr still goes to the terminal; stdout piped and parsed) and return either success or a `BuildFailure { diagnostics, summary }`.

### S33-002: Overlay page server and HMR status

| Field | Value |
| --- | --- |
| **Ticket ID** | S33-002 |
| **Title** | `ayas-dev::overlay`: HTML overlay bound on the public dev address when the build fails; `/__ayas/status` JSON on the HMR port; dev loop switches between app and overlay |
| **Priority** | P0 |
| **Type** | Dev / Overlay |
| **Effective Effort** | M |
| **Source Finding** | FR-D1, 7.7.6 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `render_overlay_page(diagnostics: &[Diagnostic], hmr_url: Option<&str>) -> String`: standalone HTML titled "Ayas build error", dark inline CSS, lists errors first then warnings with `file:line:column`, code, message and escaped snippet/rendered text, includes the HMR client script (`<script src="<hmr_url>/__ayas/hmr.js"></script>`) when provided; all diagnostic text HTML-escaped.
- [x] `OverlayServer::start(host, port, diagnostics, hmr_url)` binds the public dev address in a background runtime thread and serves every GET with the overlay page (content-type text/html; charset=utf-8); `stop()` shuts it down and joins so the port is free before the app restarts; returns an error if binding fails (dev loop logs a warning and keeps watching).
- [x] HMR server gains `GET /__ayas/status` returning JSON `{ "state": "ok"|"building"|"error", "errors": [...], "warnings": [...] }` and `HmrHandle::{set_state,set_diagnostics}` methods; messages on the WS still broadcast `error`/`ok` on transitions.
- [x] Dev loop: after stopping the app, run the JSON build; on failure start/update the overlay on `host:port`, update HMR state to error with the diagnostics, broadcast error, keep watching; on the next change keep/overlay while building, on success stop the overlay, spawn the app, set state ok and broadcast reload. Initial build failure uses the same overlay path.
- [x] Startup ordering test: overlay server binds 127.0.0.1:0 style free port, GET / returns overlay containing "Ayas build error" and the diagnostic message; stop releases the port (a second bind on the same port succeeds).
- [x] `/__ayas/status` test through the HMR handle state (HTTP GET returns JSON with state and errors).

### S33-003: CLI gate break and fix scenario

| Field | Value |
| --- | --- |
| **Ticket ID** | S33-003 |
| **Title** | Hello CLI scenario breaks `app/page.rs`, waits for the overlay with the diagnostic, restores the file, waits for the app and prints the overlay round-trip timing |
| **Priority** | P0 |
| **Type** | Tests / DevOps |
| **Effective Effort** | M |
| **Source Finding** | M3 exit (error overlay; agent reads errors data) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] New `xtask/src/smoke_overlay.rs` (or similar module to keep `cli_smoke.rs` <= 600 lines): `verify_overlay(project, addr) -> Result<String, String>` reads `app/page.rs`, appends an invalid Rust snippet (e.g. `fn broken( {`), polls GET `/` until 200 HTML containing `Ayas build error` and `app/page.rs` within 15 s; restores the original file, then polls until GET `/` returns the normal page (contains the template greeting) within 20 s; returns a line with elapsed times.
- [x] Wire into the hello scenario after the HMR/CSS checks and before stop_dev; existing hello assertions and summary lines stay; gate output includes the overlay/fix line.
- [x] Timeout errors include the last response status/body preview to ease debugging.

### S33-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S33-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-33.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-33.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(dev): error overlay and rustc diagnostics (p0)

- S33-001: cargo JSON diagnostics parser
- S33-002: overlay server and HMR status endpoint
- S33-003: CLI gate break/fix scenario
- S33-004: gate report artifacts/m3/sprint-33.json"
```
