# Sprint 57: P0 Scene layout: Node + native Style -> taffy -> display list

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Native layout and display list build |
| **Sprint Goal** | `ayas-scene` builds a scene tree from `ayas_core::Node` with classes lowered through `ayas_style::StyleEngine::compile_native`, lays it out with taffy 0.17 (flex/grid/block basics, approximate text measure), and produces positioned display list ops |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.md`; PRD FR-C6; architecture 4.11 |
| **Depends On** | Sprints 52, 56 |
| **Status** | ✅ Complete, commit 19bfc28 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m4/sprint-57.json`.

## Tickets

### S57-001: Scene tree build and class resolution

| Field | Value |
| --- | --- |
| **Ticket ID** | S57-001 |
| **Title** | `SceneNode` tree from `Node` (element/text/fragment/static/dynamic evaluated once, Suspense fallback), class attrs -> `compile_native` with caches, tag defaults (block/inline/hidden for head elements), style/class merging, warnings list |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | Display list exists; no tree/style bridge yet |
| **Status** | ✅ Complete, commit 19bfc28 |

#### Acceptance Criteria

- [x] New `ayas-scene/src/tree.rs`: `SceneNodeId` (existing type), `SceneNode { id, tag: Option<String>, text: Option<String>, style: ayas_style::native::Style, children: Vec<SceneNode> }`; `Scene { root: SceneNode, viewport: Size, warnings: Vec<String> }`; builder `build_scene(node: &Node, engine: &StyleEngine, viewport: Size) -> Scene` (or `Scene::from_node`).
- [x] Walks `NodeData`: Element (text attrs class/id/style etc), Text, Fragment, Static, Dynamic (call once), Suspense (fallback content), ignoring head-only tags (`head`, `meta`, `link`, `title`, `style`, `script`) with their subtrees; html/body treated as block containers. Stable node ids assigned in pre-order (documented deterministic order).
- [x] Class resolution: static `class` text attr and dynamic class attrs resolved to string; `engine.compile_native(&classes)` cached per class string in a `BTreeMap`/`HashMap` inside the builder; merge style values from multiple classes via compile_native's own order; inline `style` attr ignored with a warning entry (or parsed for background-color only? keep ignored+warning documented); unsupported/unknown native classes go to `Scene.warnings` as `class ...` strings from `NativeCompiled::warnings/unknown`.
- [x] Tag defaults when `display` is not set by classes: structural tags (html, body, main, section, div, article, header, footer, nav, ul, ol, li, p, h1..h6, form, label, table, pre) -> Block; phrasing (span, a, strong, em, small, code) -> Inline; button/input/textarea/select -> Flex(default style); head tags skipped. Documented in module docs; explicit `hidden`/`block`/`flex` classes override.
- [x] Tests: build from a small rsx-like Node tree (rsx! available? ayas-core tests construct Node manually; use `ayas_macros`? ayas-scene shouldn't dev-depend macros maybe fine; construct Node with builders) checks tags/text/children/ids pre-order; class cache reuse; warnings for unknown/unsupported classes; head subtree skipped; Dynamic called once; Suspense fallback used.

### S57-002: Taffy layout and positioned display list

| Field | Value |
| --- | --- |
| **Ticket ID** | S57-002 |
| **Title** | taffy 0.17 layout: native Style -> taffy Style (flex/grid/gap/padding/margin/border/size/min/max), approximate text measure, absolute rects; display list build (background rect/rrect, borders, text ops) + snapshots |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | Architecture 4.11 layout stage |
| **Status** | ✅ Complete, commit 19bfc28 |

#### Acceptance Criteria

- [x] `ayas-scene` adds `taffy = "0.17"` with the minimal features needed for flex + grid + block layout + std (inspect `cargo info taffy@0.17.0`; default features reduction; license MIT acceptable). `cargo deny` and DEPS pass; no tokio/async deps.
- [x] New `crates/ayas-scene/src/layout.rs` (split `measure.rs`/`style_map.rs` if >600): builds a `TaffyTree` mirroring the scene tree, mapping fields: display (Block/Flex/Grid/None; Inline/InlineBlock -> Block for now), flex_direction, flex_wrap, align_items, justify_content, gap -> taffy gap, padding/margin/border_width -> taffy values, width/height/min/max (Px/Percent/Auto), corners/colors are paint only. Text nodes become taffy leaf nodes with a measure closure using deterministic approximate text metrics: char advance `0.55 * font_size` (CJK/wide chars 1.0x), line height `1.2 * font_size` (line_height override), greedy word wrap on spaces given available width; `text_measure_warnings` none; document that real shaping arrives in sprint 58.
- [x] `layout_scene(&Scene) -> Layout { rects: Vec<(SceneNodeId, Rect)> }` (absolute coordinates relative to the viewport origin; taffy `Layout` location+size converted) with `Layout::get(id) -> Option<Rect>`; viewport available space definite viewport size; root at (0,0); `display:none` subtrees absent or zero-sized omitted; padding/border push children; tests: flex column with gap/padding, flex row with width percentages and flex-grow, justify-between, grid 2 columns (if taffy grid enabled), min/max width constraints, hidden element omitted, text wrapping height increases.
- [x] `build_display_list(&Scene, &Layout) -> DisplayList`: pre-order paint. For each element with bounds area > 0: if background Some -> `Op::Rect` with rect, color, radius; if border_width > 0 and border_color -> `Op::Rect` border rendering representation documented (either outer/inner border rect op with border color? Extend `Op::Rect` with `border_width: Edges` and `border_color: Option<Color>` if cleaner; keep backwards compat with sprint 56 tests via constructor helper or update tests). Text nodes -> `Op::Text { node, origin: rect origin, text, size, weight, color (style.color or default black), .. }` using layout rect; parent background before children. Optional `Scene::display_list()` convenience returning scene+layout+list or `SceneBuild { scene, layout, display_list }` from one `layout_and_build`.
- [x] Snapshot tests using `insta` (dev-dep already? add insta workspace version if needed; snapshot dir `tests/snapshots/`) over a card layout (section p-4 rounded-xl bg-primary border gap-2, h1 text-2xl, p text-muted, row of buttons justify-between) asserting layout rects and display list ops; plus unit assertions for numeric positions; snapshot gate (`cargo insta test --check`) must pass with committed snapshots.
- [x] All files <=600 lines; f32 rounding: layout values rounded/quantized? Keep raw f32 in structs; snapshots use debug format with rounded values? For deterministic snapshots format rects to 0.01 precision in a small test formatter; document.

### S57-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S57-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m4/sprint-57.json`, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M4.md) |
| **Status** | ✅ Complete, commit 19bfc28 |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-57.json` exits 0 on the VM (12 gates).
- [x] The report file is committed on `main`.
- [x] `PLAN-M4.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(scene): taffy layout and display list from Node styles (p0)

- S57-001: scene tree build and native class resolution
- S57-002: taffy layout, approximate text measure, display list
- S57-003: gate report artifacts/m4/sprint-57.json"
```
