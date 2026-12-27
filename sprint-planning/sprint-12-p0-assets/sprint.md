# Sprint 12: P0 Assets manifest and static serving

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Assets: manifest, hashed public files and static routes |
| **Sprint Goal** | `ayas-assets` hashes `public/` into `.ayas/public/assets` with a manifest, `ayas-server::Router::static_dir` serves `.ayas/public`, and `ayas dev` / `ayas build` produce both |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Build / Server |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/PRD.md` 7.6 (assets), 12 (M1); review 4.1 (`ayas-assets` L1); `PLAN-M1.md` |
| **Depends On** | Sprint 11 |
| **Status** | ✅ Complete, commit 22fe72f |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with eleven gates. Checkpoint artifact: `artifacts/m1/sprint-12.json`.

## Tickets

### S12-001: `ayas-assets` crate

| Field | Value |
| --- | --- |
| **Ticket ID** | S12-001 |
| **Title** | `scan_public`, `copy_public`, `Manifest { assets, get, hashed_url, to_json }`, `content_type_for` |
| **Priority** | P0 |
| **Type** | Assets |
| **Estimated Effort** | M |
| **Source Finding** | PRD 7.6; review 4.1 (L1) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `scan_public(dir)` walks recursively, sorts paths, computes SHA-256, builds `Asset { path, url, hashed_name, hashed_url, hash, size, content_type }`; missing `public/` yields an empty manifest.
- [x] Hashed names are `<stem>.<first 12 hex>.<ext>` under `/assets/`; `Manifest::to_json` emits stable JSON with escaped strings.
- [x] `copy_public(public_dir, out_dir)` copies each file to `out_dir/assets/<hashed_name>` and writes `out_dir/assets/manifest.json`.
- [x] Unit tests cover hashing determinism, nested paths, JSON, copying and `content_type_for`.

### S12-002: `Router::static_dir` and `Body::from_bytes`

| Field | Value |
| --- | --- |
| **Ticket ID** | S12-002 |
| **Title** | Static directory serving in `ayas-server` with traversal guard, MIME types and cache headers |
| **Priority** | P0 |
| **Type** | Server |
| **Effective Effort** | M |
| **Source Finding** | PRD 7.6; FR-B1 assets |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Router::static_dir(prefix, dir)` registers a runtime directory served after route matching and before the not-found page; invalid prefixes fail `Server::new`.
- [x] Requests reject empty, `.`, `..`, backslash or percent-encoded path components, resolve under the canonical root and return `content-type` from `ayas-assets::content_type_for`.
- [x] Files under `assets/` get `cache-control: public, max-age=31536000, immutable`; other static files get `no-cache`.
- [x] `Body::from_bytes(Vec<u8>)`; integration tests cover serving, missing files, traversal and headers.
- [x] `ayas-server` may depend on `ayas-assets` (L1); layer law stays green.

### S12-003: CLI pipeline and template

| Field | Value |
| --- | --- |
| **Ticket ID** | S12-003 |
| **Title** | CSS output moves to `.ayas/public/style.css`; `ayas dev` / `ayas build` run `copy_public`; template uses `static_dir` |
| **Priority** | P0 |
| **Type** | CLI |
| **Estimated Effort** | S |
| **Source Finding** | PRD 5.6, 7.6; M1 exit |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] CLI dependency on `ayas-assets`; new `assets` step copies `public/` into `.ayas/public` in `dev` (initial and on change) and `build`.
- [x] Template `src/main.rs` is `generated::register(Router::new()).static_dir("/", ".ayas/public")`; `/style.css` is served from the static directory.
- [x] CLI unit tests updated for the new CSS path; CLI gate still passes (page, CSS, manifest-free 404).

### S12-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S12-004 |
| **Title** | Run the gate, commit `artifacts/m1/sprint-12.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M1.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m1/sprint-12.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(assets): manifest + static serving (p0)

- S12-001: ayas-assets manifest and copy
- S12-002: Router::static_dir and Body::from_bytes
- S12-003: CLI pipeline and template static_dir
- S12-004: gate report artifacts/m1/sprint-12.json"
```
