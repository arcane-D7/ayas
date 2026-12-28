# Sprint 56: P0 `ayas-platform` and scene display list foundation

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Native platform traits and display list |
| **Sprint Goal** | New `ayas-platform` (L0) with capability/platform traits and mocks; new `ayas-scene` (L1) with geometry, display list ops, deterministic hashing and damage diff; layer map updated |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.md`; architecture-review 4.1/4.11 |
| **Depends On** | M3.7 complete; `ayas-style` native lowering (sprint 52) |
| **Status** | ✅ Complete, commit 6e81f90 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m4/sprint-56.json`.

## Tickets

### S56-001: `ayas-platform` crate (L0)

| Field | Value |
| --- | --- |
| **Ticket ID** | S56-001 |
| **Title** | L0 crate `ayas-platform`: `Capabilities`, `SafeArea`, `ThemeMode`, `Platform` trait (capabilities, theme, clipboard, notify, open_url, raw handle escape hatch, a11y/input capability flags), `PlatformError`, `MockPlatform`; no dependencies |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | S |
| **Source Finding** | PRD FR-P2/FR-P4; architecture 4.1 L0 table; crate absent |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `crates/ayas-platform` with zero dependencies, `#![forbid(unsafe_code)]`, docs, README; `xtask/src/deps.rs` layer map adds `ayas-platform` as L0 (no deps allowed).
- [x] Public API: `Capabilities { pointer, touch, hover, virtual_keyboard, ime, a11y, back_gesture, notifications: bool }` (Default all false, builder helpers or struct literal), `SafeArea { top, right, bottom, left: f32 }`, `ThemeMode { Light, Dark }`, `PlatformError` (Display + Error: Unsupported(String), Other(String)), `Platform` trait: `fn name(&self) -> &'static str`, `fn capabilities(&self) -> Capabilities`, `fn safe_area(&self) -> SafeArea`, `fn theme(&self) -> ThemeMode`, `fn clipboard_get(&self) -> Result<String, PlatformError>`, `fn clipboard_set(&self, text: &str) -> Result<(), PlatformError>`, `fn notify(&self, title: &str, body: &str) -> Result<(), PlatformError>`, `fn open_url(&self, url: &str) -> Result<(), PlatformError>`, `fn raw_handle(&self) -> Option<&(dyn std::any::Any + Send + Sync)>` (FR-P4 escape hatch).
- [x] `MockPlatform` (RefCell state) for tests: records clipboard/notify/open_url calls, configurable capabilities/theme/safe area, raw handle returns a test value.
- [x] Tests: capability defaults/flags; clipboard roundtrip; notify/open_url record and unsupported errors; raw handle downcast; `Platform` object safety (usable as `&dyn Platform`).

### S56-002: `ayas-scene` geometry, display list and damage diff

| Field | Value |
| --- | --- |
| **Ticket ID** | S56-002 |
| **Title** | L1 crate `ayas-scene`: geometry types, display list ops (rect/rrect/shadow/text/image/clip/layer) with stable hash, damage diff producing minimal dirty rectangles, tests/snapshots |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | Architecture 4.11: scene graph -> display list -> diff -> dirty rects; crate absent |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `crates/ayas-scene` L1 in workspace and `xtask/src/deps.rs` (layer L1; deps `ayas-core`, and same-layer edge `("ayas-scene","ayas-style")` added to the allowlist when sprint 57 needs it; for this sprint dependencies are `ayas-core` and `ayas-style` so the edge is needed now). No GPU/winit deps. README says headless scene crate.
- [x] `geometry.rs`: `Point { x, y: f32 }`, `Size { width, height: f32 }`, `Rect { x, y, width, height: f32 }` with `right/bottom/union/intersects/area/contains`, `Edges`/`Corners` f32 aliases or types compatible with `ayas_style::native` (reuse native `Edges`/`Corners` where sensible or convert helpers), `Transform` not required yet.
- [x] `display.rs`: `DisplayList { ops: Vec<Op> }` (Default/Clone/Debug/PartialEq); `Op` enum with `Rect { node: Option<SceneNodeId>, rect: Rect, color: Color, radius: Corners }`, `Shadow { rect, radius, color, offset_x, offset_y, blur }`, `Text { node, origin: Point, text: String, size: f32, weight: u16, color: Color }`, `Image { node, rect, source: String }`, `Clip { rect: Rect, children: Vec<Op> }`, `Layer { id: u64, children: Vec<Op> }`; `Color` type reuse `ayas_style::native::Color` or own RGBA u8 with conversion; `SceneNodeId(u64)`; `Op::bounds() -> Rect`; `DisplayList::bounds()`; `DisplayList::stable_hash() -> u64` using a documented deterministic FNV-1a over op fields (no std DefaultHasher, because it is not stable across versions); `DisplayList::is_empty()`.
- [x] `diff.rs`: `Damage { rects: Vec<Rect>, full: bool }` (with `is_empty`, `union` helper); `diff(old: &DisplayList, new: &DisplayList) -> Damage`: identical lists -> empty; common prefix/suffix of equal ops skipped; changed/new op bounds unioned into dirty rects; a change in a Layer marks that layer's bounds; if many scattered changes (e.g. > 8 segments or > 50% ops) return `full: true` with viewport bounds when provided (`diff_in(old, new, viewport: Rect)`) or always union; document algorithm. `damage.rects` merged when overlapping/touching (simple merge pass) to keep rect count minimal.
- [x] Tests `crates/ayas-scene/tests/display.rs` (or inline modules; files <=600): geometry helpers; op bounds; stable hash known value/identical lists equal and one-field change differs; diff unchanged -> empty; append one rect -> damage equals new rect bounds; change one op -> that op bounds; remove last -> old bounds; layer change -> layer bounds; full fallback for heavy churn; merge touching rects; `full` flag.
- [x] `visual.rs` placeholder? Not needed; sprint 57 adds taffy/node layout in new modules.

### S56-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S56-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m4/sprint-56.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M4.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-56.json` exits 0 on the VM (12 gates).
- [x] The report file is committed on `main`.
- [x] `PLAN-M4.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(scene): platform traits, display list and damage diff (p0)

- S56-001: ayas-platform capability and platform traits
- S56-002: ayas-scene geometry, display list, stable hash and diff
- S56-003: gate report artifacts/m4/sprint-56.json"
```
