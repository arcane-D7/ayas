# Sprint 39: P0 Dev run ownership, token CSPRNG and MCP hardening

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Dev ownership and agent credential hardening |
| **Sprint Goal** | A second `ayas dev` cannot hijack or delete a live run's lock/token; token generation fails closed without a CSPRNG; MCP input/auth edge cases and token rotation covered by tests |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Fix |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | M3.5 audit findings 1, 2 and MCP coverage notes |
| **Depends On** | Sprints 33, 36, 37 |
| **Status** | ✅ Complete, commit 646c315 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-39.json`.

## Tickets

### S39-001: Exclusive dev-run ownership and run-scoped cleanup

| Field | Value |
| --- | --- |
| **Ticket ID** | S39-001 |
| **Title** | Single live dev run per project: owner file with run id + pid, stale takeover, exit cleanup only when the run still owns the files |
| **Priority** | P0 |
| **Type** | Fix |
| **Effective Effort** | M |
| **Source Finding** | Audit finding 1 (`crates/ayas-dev/src/dev.rs:57-73,254-272`) |
| **Status** | ✅ Complete, commit 646c315 |

#### Acceptance Criteria

- [x] `ayas-dev` acquires an owner lock before touching `.ayas/dev/lock`, `.ayas/dev/lock.json`/lock contents or `.ayas/agent/token` (use `.ayas/dev/owner.lock` or equivalent `create_new`; store run_id, pid, started timestamp).
- [x] If an owner exists and its pid is alive (Linux `/proc/<pid>` check or equivalent), the new run exits with a clear error (`another ayas dev is running for this project (pid N)`) and does NOT modify the existing lock or token.
- [x] If the owner is stale (pid dead) the new run takes over and cleans stale lock/token first.
- [x] Lock JSON includes the run_id; the exit guard (normal exit and SIGINT path) removes `.ayas/dev/lock`, owner file and `.ayas/agent/token` only if the stored run_id matches this run (compare before remove).
- [x] Unit/integration tests in ayas-dev: second run rejected while owner alive and files untouched; stale owner takeover; cleanup guard does not delete files re-owned by another run; dev loop still writes token and lock and cleans on SIGINT (existing gate passes).

### S39-002: Token generation fails closed

| Field | Value |
| --- | --- |
| **Ticket ID** | S39-002 |
| **Title** | CSPRNG-only tokens: /dev/urandom on unix, no timestamp/pid fallback, error when the source fails |
| **Priority** | P0 |
| **Type** | Fix |
| **Effective Effort** | S |
| **Source Finding** | Audit finding 2 (`crates/ayas-mcp/src/token.rs:56-77`) |
| **Status** | ✅ Complete, commit 646c315 |

#### Acceptance Criteria

- [x] `token.rs` removes the time/pid hash fallback; reads 32 bytes from `/dev/urandom` (unix) and returns an error if the OS entropy source cannot be read; non-unix returns an unsupported error (no weak token).
- [x] Error path creates no token file and does not overwrite an existing token; dev loop logs the failure and continues without writing a token (endpoint then 401s).
- [x] Testable entropy abstraction (`fill_entropy` or similar internal seam) with a unit test that an entropy error returns Err and leaves no token file, plus the roundtrip/0600 tests still pass.
- [x] Comments/docs drop the fallback wording; token format remains 64 hex chars.

### S39-003: MCP auth/input edge tests and rotation

| Field | Value |
| --- | --- |
| **Ticket ID** | S39-003 |
| **Title** | MCP HTTP hardening: malformed Host/Origin, token rotation and `agent off` revocation, body limit, audit write failure behaviour documented and tested |
| **Priority** | P0 |
| **Type** | Tests / Fix |
| **Effective Effort** | M |
| **Source Finding** | Audit coverage notes (`ayas-mcp/src/http.rs`, tests/http.rs) |
| **Status** | ✅ Complete, commit 646c315 |

#### Acceptance Criteria

- [x] Host validation rejects suffix tricks (`127.0.0.1.evil.com`, `localhost.evil.com`) and accepts `127.0.0.1:<port>`, `localhost:<port>`, `[::1]:<port>`; Origin accepts only exact http origins for loopback hosts (reject `http://localhost.evil.com`, `null`, `file://`); tests for each.
- [x] Revocation: `token::remove_token` (or `ayas agent off`) makes the next MCP request 401 while the server keeps running; writing a new token makes the old bearer 401 and the new bearer 200 (re-read per request, test covers rotation).
- [x] Request body over 1 MiB is rejected (413) before JSON parsing; test with an oversized body; malformed JSON still -32700; non-object JSON (array/string) -> -32600.
- [x] Audit write failure (e.g. `.ayas/agent` path unwritable or missing parent removed): tool call still returns its result, no panic, and the handler writes a warning to stderr; test uses a root where `.ayas/agent` cannot be created as a directory (e.g. `.ayas` is a regular file) to assert the response is 200 and the server stays up.
- [x] Tests in `crates/ayas-mcp/tests/http.rs` (keep files <= 600 lines; split into `tests/http_security.rs` if needed).

### S39-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S39-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-39.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.5.md) |
| **Status** | ✅ Complete, commit 646c315 |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-39.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.5.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "fix(dev): exclusive dev runs, CSPRNG tokens and MCP hardening (p0)

- S39-001: single live dev run with run-scoped cleanup
- S39-002: fail-closed token generation
- S39-003: MCP auth/input edge tests and token rotation
- S39-004: gate report artifacts/m3/sprint-39.json"
```
