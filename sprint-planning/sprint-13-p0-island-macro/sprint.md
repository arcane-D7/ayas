# Sprint 13: P0 `#[island]` macro and SSR hydration markers

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Islands: props, wrapper, slot markers |
| **Sprint Goal** | `#[island]` wraps the component in `<ayas-island data-ay-island data-ay-props>`, SSR numbers dynamic nodes as `<ayas-slot data-ay="N">`, and a wasm32 hydration entry is generated |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Macros / Rendering |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/PRD.md` 5.3, 7.2, FR-V2; review 4.5 (hydration contract); `PLAN-M1.md` |
| **Depends On** | Sprint 05 (macros), sprint 06 (SSR) |
| **Status** | ✅ Complete, commit 4a77697 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with eleven gates. Checkpoint artifact: `artifacts/m1/sprint-13.json`.

## Tickets

### S13-001: Core props and island wrapper

| Field | Value |
| --- | --- |
| **Ticket ID** | S13-001 |
| **Title** | `Props`/`PropValue`/`PropDecode`, `parse_props`/`decode_prop`, `island::wrap` |
| **Priority** | P0 |
| **Type** | Core |
| **Estimated Effort** | M |
| **Source Finding** | Review 4.5 (payload JSON, no serde); PRD 5.3 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Flat JSON encoding for `str`/`String`, `bool`, integers, floats with escaping; `Props::with`, `to_json`, `get_raw`.
- [x] `parse_props` parses the flat object; `decode_prop` decodes typed scalars (`String`, `bool`, integers, floats) with no panic on invalid input.
- [x] `island::wrap(id, name, props, body)` emits `<ayas-island data-ay-island data-ay-name data-ay-props style="display:contents">`.
- [x] Unit tests cover escaping, round-trip decode and malformed input.

### S13-002: SSR slot markers

| Field | Value |
| --- | --- |
| **Ticket ID** | S13-002 |
| **Title** | Render dynamic nodes inside `<ayas-island>` as numbered `<ayas-slot data-ay="N">` (slot content not numbered; islands reset the counter) |
| **Priority** | P0 |
| **Type** | Renderer |
| **Estimated Effort** | M |
| **Source Finding** | Review 4.5 (hydration markers); D-02 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Outside islands rendering is unchanged (existing snapshots pass).
- [x] Inside an island every dynamic node renders once wrapped in
  `<ayas-slot data-ay="N" style="display:contents">`; nested dynamics inside the evaluated content are not numbered; a second island restarts at 0.
- [x] Test asserts the exact HTML for two islands with several dynamics.

### S13-003: `#[island]` attribute macro

| Field | Value |
| --- | --- |
| **Ticket ID** | S13-003 |
| **Title** | Macro expands the fn to wrap its body with props; generates `__ayas_hydrate_<name>` for wasm32 |
| **Priority** | P0 |
| **Type** | Macros |
| **Estimated Effort** | M |
| **Source Finding** | FR-V2; review 4.5; PRD 5.3 example |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Id is the lowercase fn name; props are serialized from every parameter (`Props::with(name, &param)`); the wrapped body runs unchanged.
- [x] Rejects attr arguments, `async`, generics, `self` and non-identifier parameters with clear syn errors.
- [x] Wasm32-only hydration entry decodes props with `decode_prop`, rebuilds the node tree and calls `::ayas::dom::hydrate_component`.
- [x] Facade re-exports the macro (`ayas::island`, `prelude`), `IntoNode`/`IntoAttr`/`IntoOptionalAttrText` and the props API.
- [x] Facade integration test: an island counter with a signal renders wrapper, props JSON, slot marker and button.

### S13-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S13-004 |
| **Title** | Run the gate, commit `artifacts/m1/sprint-13.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M1.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m1/sprint-13.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(macros): island macro + SSR markers (p0)

- S13-001: core props and island wrapper
- S13-002: SSR slot markers
- S13-003: #[island] macro and hydration entry
- S13-004: gate report artifacts/m1/sprint-13.json"
```
