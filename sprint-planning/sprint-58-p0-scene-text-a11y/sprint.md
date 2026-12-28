# Sprint 58: P0 Scene text shaping, accessibility tree and interaction

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Shaped text, a11y and hit testing |
| **Sprint Goal** | `ayas-scene` shapes/lays out text with parley (glyph positions + font catalog), builds an accessibility tree with bounds from scene + layout, and provides hit testing and focus order for native interaction |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.md`; architecture 4.10/4.11; PRD a11y MVP |
| **Depends On** | Sprint 57 layout; ayas-core a11y model |
| **Status** | ✅ Complete, commit 40609de |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m4/sprint-58.json`.

## Tickets

### S58-001: Parley text shaping, measurement and font catalog

| Field | Value |
| --- | --- |
| **Ticket ID** | S58-001 |
| **Title** | parley 0.14 text engine: real shaping + wrapping used by taffy measure and display list; shaped glyph runs in display list with a font catalog; deterministic fallback when no font is found |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | Sprint 57 approximate measure stub; architecture 4.11 text (parley) |
| **Status** | ✅ Complete, commit 40609de |

#### Acceptance Criteria

- [x] `ayas-scene` adds `parley = "0.14"` (default features; inspect API in cargo registry; deny check must pass). New `src/text.rs` with `TextEngine` (FontContext/LayoutContext; lazily created), `measure_text(text, size, weight, max_width, line_height) -> Size` using parley layout (wrapping on available width), and a deterministic fallback to the sprint 57 approximate metrics if no system font is available (documented; host and Docker both have DejaVu fonts).
- [x] Font catalog: shaped runs reference font data available to the GPU later. Define `FontId(pub u32)` and `FontCatalog { fonts: Vec<FontEntry> }` with `FontEntry { id, family: String, weight: u16, data: Arc<[u8]>, hash: u64 }` (or the cleanest mapping parley exposes, plus raw font bytes from fontique); `TextEngine::shape(text, size, weight, max_width) -> ShapedText { font: FontId, glyphs: Vec<GlyphPosition { glyph_id: u32, x: f32, y: f32, advance: f32 }>, width, height, lines: usize }`; line advances follow parley. Font bytes are cheap to share via Arc; catalog passed through scene build output.
- [x] `layout.rs` taffy measure calls the parley text engine (with optional max content width), and `build_display_list` emits shaped glyph ops instead of only raw text: extend display ops cleanly (e.g. replace `Op::Text` with `Op::TextRun { node, origin, size, weight, color, font: FontId, glyphs: Vec<GlyphPosition>, width, height, text_preview: String }` or add a glyph variant; keep stable hashing/bounds/diff working and update sprint 56/57 tests and snapshots). Glyph coordinates are relative to the text origin (baseline convention documented; GPU sprint 60 consumes them).
- [x] Scene build API surfaces the font catalog alongside scene/layout/display list (`SceneBuild` or `LayoutOutput` includes `fonts: FontCatalog`); `Scene` itself may own it if simpler; document lifetimes.
- [x] Tests: shaping of "Hello Ayas" at 16px yields non-empty glyphs with monotonic x advances and width > 0; wrapping of a long sentence at narrow width produces lines > 1 and height grows; bold weight differs from regular in catalog/metrics where fonts available; fallback path (construct engine with no fonts or a test hook) uses approximate metrics; display list contains TextRun op with FontId present in catalog; existing layout tests updated; snapshots accepted (SNAP gate green).
- [x] Files <= 600 lines; split text modules if needed; docs on public items.

### S58-002: Accessibility tree, hit testing and focus order

| Field | Value |
| --- | --- |
| **Ticket ID** | S58-002 |
| **Title** | `a11y.rs` (`SceneA11yNode` with role/name/value/bounds/state/interactive/children from scene + layout), `interact.rs` (hit test topmost, focus order with tabindex and hidden skipping); tests |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | Architecture 4.10 a11y pipeline; PRD M4 a11y from MVP |
| **Status** | ✅ Complete, commit 40609de |

#### Acceptance Criteria

- [x] New `ayas-scene/src/a11y.rs`: `SceneA11yNode { id: SceneNodeId, role: String, name: String, value: Option<String>, bounds: Rect, focusable: bool, states: Vec<String>, children: Vec<SceneA11yNode> }`; `build_a11y_tree(scene: &Scene, layout: &Layout) -> SceneA11yNode` (root node for the scene). Role mapping: semantic tags (button->button, a[href]->link, h1..h6->heading with level, input type=text/search/email/password -> textbox/searchbox etc, textarea->textbox multiline, select->combobox, ul/ol->list, li->listitem, img->img, nav/main/header/footer/section/article/form/label etc, generic containers->generic or skipped if no bounds); explicit `role` attribute wins when valid/elements schema allows (reuse ayas_elements or a small map; document). Name: aria-label -> associated text content (trimmed recursive text) -> title -> placeholder; value from `value` attribute or text for inputs (aria-valuetext?); states from aria-* booleans (`aria-checked`, `aria-expanded`, `aria-selected`, `aria-disabled`, `aria-hidden`), disabled, hidden styles; `bounds` from layout absolute rect; display:none nodes and aria-hidden subtrees excluded (aria-hidden present with true excludes, false keeps); focusable = interactive tag or tabindex >= 0.
- [x] New `ayas-scene/src/interact.rs`: `hit_test(scene, layout, point: Point) -> Option<SceneNodeId>` returns the deepest/topmost painted node containing the point (reverse pre-order, children over parent, zero-size/display none skipped; nodes with only text leaf return the element node when no smaller element contains it); `hit_test_chain` maybe returns path root->target; `focus_order(scene, layout) -> Vec<SceneNodeId>` returns focusable nodes: tabindex > 0 first by ascending tabindex then document order, then tabindex 0/default interactive in pre-order, negative tabindex excluded, display none/aria-hidden excluded; `next_focus(order, current, backwards) -> Option<SceneNodeId>` helper cycles (optional but useful). Document that bounds require a prior layout.
- [x] Tests `crates/ayas-scene/tests/a11y_interact.rs`: card with heading/button/link/input/list: roles/names/bounds; aria-label overrides text; aria-hidden subtree excluded; button focusable, heading not; hit test point on button returns button id, point on empty area returns root/None per documented rule, overlapping children pick deepest/later; focus order with tabindex 2, tabindex -1, default buttons/inputs; next_focus forward/backward wrap. Tests <= 600 lines (split files if needed).

### S58-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S58-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m4/sprint-58.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M4.md) |
| **Status** | ✅ Complete, commit 40609de |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-58.json` exits 0 on the VM (12 gates).
- [x] The report file is committed on `main`.
- [x] `PLAN-M4.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(scene): parley text shaping, a11y tree and interaction (p0)

- S58-001: parley shaping, measurement and font catalog
- S58-002: accessibility tree, hit testing and focus order
- S58-003: gate report artifacts/m4/sprint-58.json"
```
