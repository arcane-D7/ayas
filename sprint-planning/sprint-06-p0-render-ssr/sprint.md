# Sprint 06: P0 SSR HTML renderer and escaping

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | SSR renderer |
| **Sprint Goal** | `ayas-render-ssr` writes `Node` trees as escaped HTML (string, document, streaming `fmt::Write`), pinned by insta snapshots, with the `WASM` gate active |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Renderer |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/architecture-review-01.md` section 5, PR 6; section 4.4, 4.5, 4.12; charter 13 (gate 8) |
| **Depends On** | Sprint 04 (`ayas-core`), sprint 05 (`rsx!`) |
| **Status** | ✅ Complete, commit 24e1162 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with ten gates (FMT, CLIPPY, TEST, DEPS, SIZE, DENY, DOC, WASM,
SNAP, SCHEMA). Checkpoint artifact: `artifacts/m0/sprint-06.json`.

## Tickets

### S06-001: Escaping module

| Field | Value |
| --- | --- |
| **Ticket ID** | S06-001 |
| **Title** | `escape_text`, `escape_attribute`, `write_escaped_text`, `write_escaped_attribute` |
| **Priority** | P0 |
| **Type** | Security |
| **Estimated Effort** | S |
| **Source Finding** | Review 4.5, F-12; charter 16; PRD 9.7 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Text escapes `&`, `<`, `>`; attributes also escape `"` (`&quot;`) and `'` (`&#x27;`).
- [x] Escaping is byte-wise over UTF-8 and leaves non-ASCII text untouched.
- [x] Unit tests cover text, attributes, quotes, unicode and buffer writing.

### S06-002: HTML writer

| Field | Value |
| --- | --- |
| **Ticket ID** | S06-002 |
| **Title** | `render`, `render_document`, `write_node` over `NodeData` and attribute values |
| **Priority** | P0 |
| **Type** | Renderer |
| **Estimated Effort** | M |
| **Source Finding** | Review 4.4 (renderers consume the same IR); PRD 5.3 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Elements render with attributes in source order; void elements (`ayas-elements`) render without a closing tag.
- [x] Boolean attributes render bare; text attributes render quoted and escaped; dynamic attributes are evaluated once, escaped and omitted when `None`.
- [x] Text, fragments, static subtrees and dynamic slots render; keys are ignored.
- [x] `render_document` prefixes `<!DOCTYPE html>`; `write_node` writes into any `fmt::Write`.
- [x] Crate depends only on `ayas-core` and `ayas-elements`; no CFG platform code; wasm-compatible.

### S06-003: Renderer tests and snapshots

| Field | Value |
| --- | --- |
| **Ticket ID** | S06-003 |
| **Title** | Unit escaping tests, 11 integration tests, insta HTML snapshots |
| **Priority** | P0 |
| **Type** | Tests |
| **Estimated Effort** | S |
| **Source Finding** | Charter 9 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Snapshots: static page and dynamic slots/classes (initial state).
- [x] Tests cover escaping of text and attribute values (static, expression and dynamic), boolean attributes, omitted false attributes, fragments, static/dynamic nodes, doctype and streaming writes.

### S06-004: `WASM` gate and check-deps correction

| Field | Value |
| --- | --- |
| **Ticket ID** | S06-004 |
| **Title** | `WASM` gate in `cargo xtask ci`; `check-deps` ignores dev-dependencies |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | S |
| **Source Finding** | Review 4.12; charter 13 (gate 8) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `WASM` gate runs `cargo check --target wasm32-unknown-unknown -p ayas-elements -p ayas-reactive -p ayas-core -p ayas-render-ssr`.
- [x] CI workflow adds the wasm32 target; `CONTRIBUTING.md` documents `rustup target add wasm32-unknown-unknown`.
- [x] `check-deps` skips dev-dependencies (the layer law governs normal and build dependencies), so test-only dev edges do not trip the gate; documented in `xtask/src/deps.rs`.

### S06-005: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S06-005 |
| **Title** | Run the gate, commit `artifacts/m0/sprint-06.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m0/sprint-06.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `sprint-overview.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(render-ssr): Html renderer + escaping (p0)

- S06-001: text and attribute escaping
- S06-002: render, render_document, write_node
- S06-003: renderer tests and insta snapshots
- S06-004: WASM gate; check-deps skips dev-dependencies
- S06-005: gate report artifacts/m0/sprint-06.json"
```
