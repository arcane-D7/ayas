# Sprint 42: P0 Config validation, transactional agent init and CSS tokens path

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Strict config and safe setup |
| **Sprint Goal** | `ayas.toml` rejects wrong types and invalid budgets instead of silently defaulting; `ayas agent init` validates and computes both files before writing anything; `get_design_tokens` reads the configured CSS path |
| **Duration Estimate** | ~0.75 day |
| **Priority** | P0 |
| **Sprint Type** | Fix |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | M3.5 audit findings 7, 8 and 9 |
| **Depends On** | Sprints 34, 36 |
| **Status** | ✅ Complete, commit beee1fe |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m3/sprint-42.json`.

## Tickets

### S42-001: Strict `ayas.toml` typing and budget validation

| Field | Value |
| --- | --- |
| **Ticket ID** | S42-001 |
| **Title** | `ayas-dev::config`: wrong types for `app_dir`, `css`, `dev_host`, unknown `[budget]` keys and `warn_mb > max_mb` are errors; tests for the invalid matrix and valid boundaries |
| **Priority** | P0 |
| **Type** | Fix |
| **Effective Effort** | M |
| **Source Finding** | Audit finding 7 (`crates/ayas-dev/src/config.rs:57-88,101-107`) |
| **Status** | ✅ Complete, commit beee1fe |

#### Acceptance Criteria

- [x] Parsing returns a clear error naming the key for: `app_dir`/`css`/`dev_host` present but not a string; `[budget]` with any key other than `max_mb`/`warn_mb`; `max_mb`/`warn_mb` not a positive integer (0 or negative or string); `warn_mb > max_mb`. Errors propagate from `ayas dev`, `ayas doctor` and any consumer of the config.
- [x] Valid cases keep working: defaults when the keys/table are absent, `warn_mb == max_mb` accepted, arbitrary unknown top-level keys still ignored (do not break existing projects).
- [x] Tests in config module/tests: at least 8 invalid cases (one per wrong type/key) and 3 valid boundary cases; existing config tests updated.

### S42-002: Transactional `ayas agent init`

| Field | Value |
| --- | --- |
| **Ticket ID** | S42-002 |
| **Title** | `ayas-mcp::agent::init` validates and computes AGENTS.md and `.mcp.json` outputs before writing either; atomic temp+rename writes; invalid `.mcp.json` leaves files byte-for-byte unchanged |
| **Priority** | P0 |
| **Type** | Fix |
| **Effective Effort** | M |
| **Source Finding** | Audit finding 8 (`crates/ayas-mcp/src/agent.rs:13-34`) |
| **Status** | ✅ Complete, commit beee1fe |

#### Acceptance Criteria

- [x] `init` reads existing `AGENTS.md` (if any) and `.mcp.json` (if any), parses/validates both and builds both final contents in memory before any write; invalid `.mcp.json` (bad JSON or non-object) or unreadable file returns Err without creating or modifying `AGENTS.md` or `.mcp.json`.
- [x] Both files are written via temp file in the same directory + rename (unique temp name, cleanup on error); permissions unchanged on existing files where practical; idempotent rerun yields identical bytes; preserves surrounding AGENTS.md text/whitespace and other `.mcp.json` entries.
- [x] Tests in `crates/ayas-mcp/tests/agent.rs`: invalid `.mcp.json` leaves existing `AGENTS.md` byte-for-byte unchanged and does not create `.mcp.json.tmp`; missing AGENTS.md with invalid `.mcp.json` creates neither file; success writes both; rerun idempotent; merge preserves others.

### S42-003: Design tokens follow the configured CSS path

| Field | Value |
| --- | --- |
| **Ticket ID** | S42-003 |
| **Title** | `DevAgentProvider::get_design_tokens` reads the project's configured `css` path (resolved against the project root), with `theme.css` as default |
| **Priority** | P0 |
| **Type** | Fix |
| **Effective Effort** | S |
| **Source Finding** | Audit finding 9 (`crates/ayas-dev/src/agent_provider.rs:96-115`) |
| **Status** | ✅ Complete, commit beee1fe |

#### Acceptance Criteria

- [x] `DevAgentProvider` receives the resolved CSS path (from `Config`, default `theme.css` joined to root) instead of hardcoding; `get_design_tokens` parses that file and returns the same JSON shape; missing file returns an empty object or clear error as today (document which).
- [x] Dev loop passes the configured path when building the provider; config change while running is picked up on restart.
- [x] Tests in `crates/ayas-dev/tests/agent_provider.rs`: project with custom `css = "tokens.css"` returns its tokens; default `theme.css` still works; missing custom file behaves consistently.

### S42-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S42-004 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m3/sprint-42.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M3.5.md) |
| **Status** | ✅ Complete, commit beee1fe |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m3/sprint-42.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M3.5.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "fix(config): strict ayas.toml, transactional agent init and CSS tokens path (p0)

- S42-001: strict config typing and budget validation
- S42-002: transactional agent init
- S42-003: design tokens follow configured CSS path
- S42-004: gate report artifacts/m3/sprint-42.json"
```
