# Sprint 67: P0 Scrolling

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Scrolling |
| **Sprint Goal** | Wheel scrolling end to end: `EventPayload::Scroll`, winit `MouseWheel` mapping, `overflow-y-auto` style, scrollable containers with clipped and shifted painting, hit testing and a11y bounds, scroll-ancestor dispatch, scroll-into-view helper, notes sidebar scrolling |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.1.md`; M4 audit 2026-12-29 (item 5, item 1 lists clipped) |
| **Depends On** | Sprint 66 |
| **Status** | ✅ Complete, commit 928d29d |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered unless every ticket is complete.**

## Health Check Commands

`cargo xtask ci --report artifacts/m4/sprint-67.json`. Docker: window_smoke and notes_smoke.

## Tickets

### S67-001: Scroll event transport and style class

| Field | Value |
| --- | --- |
| **Ticket ID** | S67-001 |
| **Title** | `EventPayload::Scroll { x, y, dx, dy }`, winit `MouseWheel` mapping with cursor position, `overflow-y-auto` / `overflow-y-scroll` / `overflow-hidden` style lowering |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | S |
| **Source Finding** | Audit item 5 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-core::EventPayload` gains `Scroll { x: f64, y: f64, dx: f64, dy: f64 }` with docs: `x`/`y` cursor position in logical window coordinates, `dx`/`dy` in logical pixels, positive `dy` scrolls toward the end of the content (down). Update every exhaustive match in the workspace (grep `EventPayload::`), including tests, without breaking existing events.
- [x] `ayas-desktop::input::InputMapper` maps `WindowEvent::MouseWheel { delta, .. }` using the stored cursor position from `CursorMoved`: `LineDelta(x, y)` -> `dy = -y * 40.0`, `dx = -x * 40.0` (so wheel down, winit y < 0, yields positive dy = scroll down); `PixelDelta(p)` -> `dx = p.x`, `dy = p.y` (document the platform convention; tests cover both variants and both signs). Helper `fn wheel_delta(delta: &MouseScrollDelta) -> (f64, f64)` pure and tested.
- [x] `ayas-style::native::Style` gains `overflow_y: Option<Overflow>` with `enum Overflow { Visible, Hidden, Scroll }` (default None treated as Visible), lower supports `overflow-hidden` -> Hidden, `overflow-y-auto` and `overflow-y-scroll` -> Scroll, `overflow-visible` -> Visible; `compile_native` accepts these classes with no unknown-class warning. Ensure the utility->native path actually forwards them (inspect `StyleEngine::compile_native` and `utility.rs`: add the classes wherever utilities are translated; unit test compile_native of an element with `h-[200px] overflow-y-auto` returns Overflow::Scroll and no warnings).
- [x] `cargo test -p ayas-core -p ayas-style -p ayas-desktop` passes, clippy clean.

### S67-002: Scrollable containers in scene layout, paint, hit test and a11y

| Field | Value |
| --- | --- |
| **Ticket ID** | S67-002 |
| **Title** | `scroll-top` element attribute -> `SceneNode.scroll_offset`; paint clips children and shifts them by -offset; hit test and a11y bounds respect clip and offset; `scroll_ancestor`, `scroll_range`, `scroll_into_view` helpers |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | L |
| **Source Finding** | Audit item 5 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-scene::SceneNode` stores `scroll_offset: f32` (default 0) and `overflow_y: Overflow` (from the resolved Style); `build_scene` reads the attribute `scroll-top` (dynamic attribute allowed; parse f32, negative/NaN -> 0) on elements whose style has overflow Scroll (ignore on others, or document). Node builder convenience `Node::scroll_top(f32)` if it fits the existing attr model (optional).
- [x] Painting: children of a scroll container are painted inside `Op::Clip { rect: container_rect, children: [...] }` with every child op shifted up by `scroll_offset` (container background/border painted unshifted outside the clip). Use the existing `Op::Clip` contract; do not shift the container's own box. Test: a 200 px tall container with 3 x 80 px children and offset 50 emits a Clip with children shifted by -50.
- [x] Geometry helpers (documented, tested): `scroll_ancestor(scene, node) -> Option<SceneNodeId>` finds the nearest ancestor (including self) with `overflow_y == Scroll` (walk the scene tree; no parent pointers yet, recursive path is fine); `content_extent(scene, layout, container) -> (content_height, viewport_height, max_offset)` from laid-out child bounds (bottom-most edge minus container top, max 0); `scroll_into_view(current_offset, max_offset, viewport_height, item_top_rel, item_bottom_rel) -> f32` returns the smallest clamped offset change that makes the item fully visible (no change if already visible; top alignment when item is above; bottom alignment when below). Unit tests with concrete numbers.
- [x] Hit testing: `hit_test` accounts for scroll containers: children outside the container rect are not hit; inside, hit position is shifted by +scroll_offset when descending into the container (so clicks land on the visually shifted child). Tests: click on a child at its shifted position hits it, click outside the container does not, click in a gap after scrolling hits the right node.
- [x] A11y tree bounds: nodes inside a scrolled container report bounds shifted by -offset and clipped to the container rect (fully clipped nodes may keep their bounds clamped to zero size or be omitted; document). Test with a scrolled container.
- [x] Host: `dispatch_event` for `EventPayload::Scroll` hit-tests the event coordinates, walks up with `scroll_ancestor` and delivers the event via `app.on_node_event(scroll_node, &event)` (no focus change); when no scrollable ancestor exists the event is dropped (document). Ensure pointer events still dispatch as before. Unit test through a pure helper if the host loop cannot be instantiated.
- [x] `cargo test -p ayas-scene -p ayas-desktop` passes, clippy clean.

### S67-003: Notes sidebar scrolling

| Field | Value |
| --- | --- |
| **Ticket ID** | S67-003 |
| **Title** | Notes sidebar becomes a scrollable list (`overflow-y-auto`, `scroll-top` state, wheel handling via `on_node_event`, scroll into view on add/select/Tab focus) |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | S |
| **Source Finding** | Audit item 1 (long lists clipped) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `NotesApp` keeps `list_scroll: f32`; the sidebar note list container uses `class="flex-1 overflow-y-auto gap-2 flex flex-col"` (plus sensible height: sidebar `h-full` or flex column) with `scroll-top={list_scroll.to_string()}`; each note button unchanged.
- [x] `on_node_event` handles `EventPayload::Scroll { dy, .. }` for the list container: `list_scroll = clamp_scroll(list_scroll + dy, max_offset from content_extent using the stored layout)`, returns with a redraw (host redraws after events). Unit test the pure update helper with a fake max offset.
- [x] Scroll into view: on focus change to a note button or after creating a new note, adjust `list_scroll` with `scroll_into_view` using the button rect from the stored layout relative to the container. Unit test with 30 notes: selecting the last note scrolls the list so it is visible; adding a note keeps the new note visible.
- [x] Notes smoke still exits 0 in Docker; report the new RGBA checksum (the default notes file has one note, so geometry may not change; if the classes change the checksum, record the new value).
- [x] `cargo test -p desktop-notes` passes.

### S67-004: Gate green, Docker smokes, report committed

| Field | Value |
| --- | --- |
| **Ticket ID** | S67-004 |
| **Title** | Orchestrator runs the full gate (`artifacts/m4/sprint-67.json`), Docker window_smoke and notes_smoke, records evidence, commits and records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | PLAN-M4.1 rules |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-67.json` exits 0 (12 gates).
- [x] Docker window_smoke and notes_smoke exit 0; notes checksum recorded.
- [x] Report committed; `PLAN-M4.1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(scene): wheel scrolling, clipped scroll containers and notes sidebar (p0)

- S67-001: Scroll event payload, wheel mapping and overflow style
- S67-002: scroll containers in paint, hit test and a11y
- S67-003: notes sidebar scrolling and scroll into view
- S67-004: gate report artifacts/m4/sprint-67.json"
```
