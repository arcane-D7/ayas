# Sprint 68: P0 Menu bar and absolute positioning

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Menu bar |
| **Sprint Goal** | Menu bar model and state machine (menus, items, separators, shortcuts, mnemonics), native absolute positioning for dropdown panels, and a working File/Edit menu in the notes exemplar driven by pointer and keyboard |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.1.md`; M4 audit 2026-12-29 (FR-P2 menus) |
| **Depends On** | Sprints 66, 67 |
| **Status** | ✅ Complete, commit 34af028 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered unless every ticket is complete.**

## Health Check Commands

`cargo xtask ci --report artifacts/m4/sprint-68.json`. Docker: window_smoke and notes_smoke.

## Tickets

### S68-001: Native absolute positioning and inset utilities

| Field | Value |
| --- | --- |
| **Ticket ID** | S68-001 |
| **Title** | `absolute`/`relative` with `top`/`left`/`right`/`bottom` insets (px and percent, `inset-0`, `top-full`) lowered to taffy `Position::Absolute` + inset, painted and hit-tested; unit tests |
| **Priority** | P1 |
| **Type** | Feature |
| **Estimated Effort** | M |
| **Source Finding** | PRD 9.5 lists `position: absolute` as a native gap; dropdown panels need it |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-style::native::Style` gains inset fields (e.g. `inset: Edges` of an optional length type supporting px and percent, or four `Option<Length>` fields with `Percent(f32)`; pick what fits the existing `Length` enum) and lower supports declarations `top`, `right`, `bottom`, `left` with px and percent values. Utility classes `absolute`, `relative`, `inset-0`, `top-0`, `left-0`, `top-full`, `left-full`, and arbitrary `top-[Npx]` / `left-[Npx]` / `right-[Npx]` / `bottom-[Npx]` compile via `compile_native` with no unknown-class warning. Inspect `ayas-style/src/utility.rs` and `native/lower.rs` to see how existing arbitrary values (`w-[260px]`) reach `lower`; add the missing declarations/utilities where they belong.
- [x] `ayas-scene/src/layout.rs` maps `Position::Absolute`/`Relative` and the insets into the taffy style (`position`, `inset`), including percent insets; relative positioning without insets must not shift layout.
- [x] Tests in `ayas-style` (lowering) and `ayas-scene` (layout): a relative parent with an absolute child `top-full left-0` places the child at the parent's bottom-left; the child's height does not push following siblings; an absolute child with `inset-0` fills the parent; percent inset resolves against the parent size. Painting order keeps the child after its parent's content (drop-down drawn over siblings that come earlier in the tree).
- [x] Hit testing and a11y bounds use the laid-out absolute rects unchanged (existing code should already use layout rects; add a test that a click inside an absolutely positioned child hits it).
- [x] Clippy clean; files <= 600 lines.

### S68-002: Menu model and state machine

| Field | Value |
| --- | --- |
| **Ticket ID** | S68-002 |
| **Title** | `ayas-desktop::menu`: `Menu`, `MenuItem`, `MenuBar`, `MenuState` with open/close, pointer and keyboard navigation, mnemonics, arrow keys, Enter, Escape; pure tests |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | M |
| **Source Finding** | FR-P2 menus |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] New `crates/ayas-desktop/src/menu.rs` (public module, documented): `MenuItem::{Action { id: String, label: String, shortcut: Option<String> }, Separator}`, `Menu { label: String, items: Vec<MenuItem> }`, `MenuBar { menus: Vec<Menu> }` with `mnemonic(&self, ch: char) -> Option<usize>` (first alphabetic char of the label, case-insensitive; document), `MenuState { open: Option<usize>, active: Option<usize> }` with methods: `is_open`, `open_menu(index)`, `close()`, `toggle(index)`, `switch(delta: i32)` (ArrowLeft/ArrowRight cycles menus while open, resets active), `move_item(delta: i32)` (ArrowDown/ArrowUp skips separators, wraps or clamps, document), `activate(&self, bar) -> Option<String>` (returns the action id of the active item), `click_menu(index, bar) -> outcome` (toggles or switches), `click_item(index) -> Option<String>`, and `handle_key(key: &str, alt: bool, bar: &MenuBar) -> MenuOutcome` where `MenuOutcome::{Ignored, Handled, Action(String)}`: Escape closes and is Handled when open; Arrow/Down/Up/Left/Right/Enter handled when open; Alt+letter opens a menu when closed; plain keys ignored.
- [x] `MenuBar::shortcut_ids(&self) -> Vec<ShortcutBinding>` or a documented helper returning `alt+<mnemonic>` bindings with ids `menu:<index>` so the host shortcut map can open menus before control dispatch.
- [x] Unit tests: open via Alt+letter, toggle same menu closes, switching menus resets active item, down/up skipping separators with wrap, Enter returns the action id and closes (document whether activation closes the menu: it must close), Escape closes, click item returns action, unknown mnemonic ignored. No window required.
- [x] `cargo test -p ayas-desktop` passes, clippy clean.

### S68-003: Notes exemplar menu bar

| Field | Value |
| --- | --- |
| **Ticket ID** | S68-003 |
| **Title** | File and Edit menus in `examples/desktop-notes` rendered with `rsx!` (absolute dropdown), pointer and keyboard driven, wired to real actions |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | M |
| **Source Finding** | FR-P2 menus |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `NotesApp` owns a `MenuBar { menus: [File, Edit] }` and `MenuState`: File = New note (Ctrl+N), Delete note, Separator, maybe Close? no quit API: keep New note and Delete note; Edit = Copy (Ctrl+C), Cut (Ctrl+X), Paste (Ctrl+V), Select all (Ctrl+A). Render the bar at the top of the main layout: a horizontal row (`flex gap-1 p-1 bg-[#e2e8f0]`), each menu wrapped in a `relative` container with a button (`id="menu-{label.lowercase()}"`, `data-menu="{index}"`) and, when open, an absolute dropdown panel (`absolute top-full left-0 w-[180px] flex flex-col bg-[#ffffff] border rounded p-1 gap-1`) with item buttons (`id="menu-item-{id}"`, `data-menu-item="{index}"`) showing label and shortcut hint; separators render as a thin divider.
- [x] Pointer: clicking a menu button toggles/switches via `MenuState::click_menu`; clicking an item runs the action and closes; clicking anywhere else (pointerdown on another node) closes an open menu. Use the existing `on_scene` id mapping (ids/data attributes) for node -> menu/item resolution.
- [x] Keyboard: `shortcuts()` adds `alt+<mnemonic>` for each menu (from `MenuBar`), plus while a menu is open the menu keys (up, down, left, right, enter, escape) as app shortcuts; `on_shortcut` routes `menu:*` ids to `MenuState::open_menu/toggle` and menu keys to `handle_key`, executing returned actions. Menu actions call the same internal helpers as Ctrl+N/C/X/V/A and Delete.
- [x] Tests (no window): opening via Alt+F shortcut, moving items, activating New note creates a note and closes the menu; clicking outside closes; Edit > Select all then Copy returns the focused field text through the mock clipboard (reuse the existing mock platform tests).
- [x] `examples/desktop-notes/tests/` pass; notes_smoke exits 0 in Docker (report the new RGBA checksum; the menu bar changes the image).

### S68-004: Gate green, Docker smokes, report committed

| Field | Value |
| --- | --- |
| **Ticket ID** | S68-004 |
| **Title** | Orchestrator runs the full gate (`artifacts/m4/sprint-68.json`), Docker window_smoke and notes_smoke, records evidence, commits and records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | PLAN-M4.1 rules |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-68.json` exits 0 (12 gates).
- [x] Docker window_smoke and notes_smoke exit 0; notes checksum recorded.
- [x] Report committed; `PLAN-M4.1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(desktop): menu bar with absolute dropdowns and native insets (p0)

- S68-001: native absolute positioning and inset utilities
- S68-002: menu model and state machine
- S68-003: notes exemplar File and Edit menus
- S68-004: gate report artifacts/m4/sprint-68.json"
```
