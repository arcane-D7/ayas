# Sprint 66: P0 TextEdit v2: caret, selection, focus ring and clipboard editing

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | TextEdit v2 |
| **Sprint Goal** | Paint caret, selection and a focus ring for focused desktop nodes through a host decoration overlay computed from shared shaping metrics, and make copy/cut/paste work through the desktop platform and app shortcuts in the notes exemplar |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.1.md`; M4 audit 2026-12-29 (item 5) |
| **Depends On** | Sprint 65 |
| **Status** | ✅ Complete, commit a2f0b74 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered unless every ticket is complete.**

## Health Check Commands

`cargo xtask ci --report artifacts/m4/sprint-66.json`. Docker: window_smoke and
notes_smoke (`tools/m4-vm/m4-docker.sh --xvfb sh -c 'cd /work/ayas && cargo run -p desktop-notes --features smoke --bin notes_smoke'`).

## Tickets

### S66-001: Decoration overlay in the host (`on_layout`, `Decorations`)

| Field | Value |
| --- | --- |
| **Ticket ID** | S66-001 |
| **Title** | `DesktopApp::on_layout(&Scene, &Layout)` + `DesktopApp::decorations() -> Vec<Decoration>`; host paints decorations above the scene and a focus ring around the focused node |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | M |
| **Source Finding** | Audit item 5 (InputText has no caret/selection/focus visuals) |
| **Status** | ✅ Complete |

#### Context

`DesktopApp` receives the scene after each build (`on_scene`) but not the layout, and the
host has no way to draw app overlays. The display list supports `Op::Rect { node, rect,
color, radius }`. `paint_text` shapes text with `ayas_scene::text::TextEngine`
(font size default 16, weight default 400).

#### Acceptance Criteria

- [x] `ayas-scene` exposes a small public `Decoration { rect: Rect, color: Color, radius: f32 }` type (documented; convert to `Op::Rect { node: None, .. }`).
- [x] `DesktopApp` gains `fn on_layout(&mut self, _scene: &ayas_scene::Scene, _layout: &ayas_scene::Layout) {}` and `fn decorations(&self) -> Vec<ayas_scene::Decoration> { Vec::new() }` (documented). Host redraw order: `build_scene_data` -> `app.on_layout(&scene, &layout)` -> `app.on_scene(&scene)` -> append decorations as `Op::Rect` at the end of the display list -> append the focus ring -> publish a11y -> render. Decorations must not affect layout or hit testing.
- [x] Host draws a focus ring around the focused node bounds when focus exists: 4 thin rects (2 logical px) just outside or on the edge of the node rect, default colour #3b82f6, drawn before the app decorations or after them (document the order so the caret stays visible; prefer ring first, app decorations last). Pure helper `focus_ring(rect: Rect) -> [Decoration; 4]` with unit tests (bounds, thickness, no negative sizes for tiny rects).
- [x] Existing callers without `on_layout`/`decorations` compile unchanged; `window_smoke` and `notes_smoke` still exit 0 in Docker.
- [x] Unit tests in `ayas-desktop` for the decoration-to-op conversion and focus ring helper; gate quick clean.

### S66-002: Caret and selection rects from shared text shaping

| Field | Value |
| --- | --- |
| **Ticket ID** | S66-002 |
| **Title** | `ayas-scene::text` caret/selection metric helpers used by `ayas-desktop::text_edit::field_decorations`; notes app renders caret and selection for the focused field |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | M |
| **Source Finding** | Audit item 5 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-scene/src/text.rs` adds documented helpers computed with the same `TextEngine` shaping used by paint: `caret_rect(text: &str, cursor_chars: usize, font_size: f32, weight: u16, wrap_width: f32) -> (f32 /*x*/, f32 /*y*/, f32 /*line_height*/)` relative to the text origin, and `selection_rects(text: &str, start_chars: usize, end_chars: usize, font_size: f32, weight: u16, wrap_width: f32) -> Vec<Rect>` (one rect per line segment; empty when start == end). Handle multi-line text (newlines and wrapping), cursor at start/end, cursor inside a char safe (chars, not bytes). Unit tests for empty text, ascii, newline, wrap, selection across lines.
- [x] `ayas-desktop::text_edit` adds `pub fn field_decorations(edit: &TextEdit, rect: Rect, font_size: f32, weight: u16, origin: (f32, f32)) -> Vec<Decoration>`: selection rects (translucent blue, e.g. rgba(59,130,246,90)) clipped to the field rect, then the caret (2 px wide, line height of the caret line, colour near-black or white depending on nothing for now: use #0f172a, 1 px minimum height). Returns at most selection rects + 1 caret; unit tests call it with a `TextEdit` with selection and cursor moved (no window needed).
- [x] Notes app: implement `on_layout` (store title/body rects from `layout.get(id)` using the ids map from `on_scene`; note `on_layout` runs before `on_scene`, so resolve ids in `on_scene` first or store the layout and lookup in `decorations`) and `decorations()` returning `field_decorations` for the focused field (title single_line, body multiline) using the field rect and the store text. Test the pure geometry path if practical; the visual proof is the Docker notes_smoke plus unit tests of `field_decorations`.
- [x] `cargo test -p ayas-scene -p ayas-desktop -p desktop-notes` passes; clippy clean.

### S66-003: Copy, cut and paste through the platform

| Field | Value |
| --- | --- |
| **Ticket ID** | S66-003 |
| **Title** | `TextEdit::{copy, cut, paste}` helpers; notes app handles Ctrl+C/X/V (and Ctrl+A) through `ShortcutMap` + `DesktopPlatform` clipboard |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | S |
| **Source Finding** | Audit item 5; FR-P2 clipboard |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `TextEdit` adds `pub fn copy(&self) -> Option<String>` (selected text, None without selection), `pub fn cut(&mut self) -> Option<String>` (removes selection, cursor to start, returns text), `pub fn paste(&mut self, text: &str)` (replaces selection or inserts at cursor using the same path as `insert`). Tests for selection, multi-byte chars, no selection.
- [x] Notes app: store the `DesktopPlatform` from `on_platform`; declare shortcuts `ctrl+n` (new note), `ctrl+c`, `ctrl+x`, `ctrl+v` (and `ctrl+a` select all?) in `shortcuts()`; in `on_shortcut` apply to the focused field using the platform clipboard, save and return true; when no field focused return false (let the key pass). Provide unit tests for the app-level helper (`apply_clipboard(action)` style) with a mock platform and in-memory store, no window required.
- [x] If the clipboard call fails, record the error in the notes status line (store.last_error) instead of panicking.
- [x] Notes smoke still exits 0 in Docker; `cargo test -p ayas-desktop -p desktop-notes` passes.

### S66-004: Gate green, Docker smokes, report committed

| Field | Value |
| --- | --- |
| **Ticket ID** | S66-004 |
| **Title** | Orchestrator runs the full gate (`artifacts/m4/sprint-66.json`), Docker window_smoke and notes_smoke, records evidence, commits and records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | PLAN-M4.1 rules |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-66.json` exits 0 (12 gates).
- [x] Docker window_smoke and notes_smoke exit 0; notes checksum recorded.
- [x] Report committed; `PLAN-M4.1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(desktop): caret, selection, focus ring and clipboard editing (p0)

- S66-001: decoration overlay and host focus ring
- S66-002: caret and selection rects from shared shaping
- S66-003: copy, cut, paste through the desktop platform
- S66-004: gate report artifacts/m4/sprint-66.json"
```
