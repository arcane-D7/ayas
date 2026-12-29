# Sprint 62: P0 Desktop accessibility, focus and text editing

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | AccessKit, focus and text input |
| **Sprint Goal** | AccessKit adapter for the desktop host driven by the scene a11y tree, keyboard focus traversal and activation, a reusable `TextEdit` buffer with selection and IME commits, `DesktopApp` focus/target callbacks; pure tests and window smoke in Docker |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.md`; PRD M4 a11y MVP; architecture 4.10 |
| **Depends On** | Sprints 58 (a11y tree/interact), 61 (desktop host) |
| **Status** | ✅ Complete, commit 4ad89ab |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m4/sprint-62.json`. Window smoke in Docker:
`tools/m4-vm/m4-docker.sh --xvfb sh -c 'cd /work/ayas && cargo run -p ayas-desktop --features window-tests --bin window_smoke'`.

## Tickets

### S62-001: AccessKit adapter and scene a11y mapping

| Field | Value |
| --- | --- |
| **Ticket ID** | S62-001 |
| **Title** | accesskit 0.25 + accesskit_winit 0.34 adapter in the desktop host; map `SceneA11yNode` -> accesskit::Node (roles, name, value, bounds with DPI scale, states, actions, focus), tree update on render/focus changes; pure mapping tests + window smoke |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | PRD M4 a11y from MVP; sprint 58 a11y tree exists |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas-desktop` deps add `accesskit = "0.25"` and `accesskit_winit = { version = "0.34", default-features = false, features = ["rwh_06", "accesskit_unix", "async-io"] }` (or minimal Linux features; keep winit x11 feature in our dep; check DENY licenses and host compile; if accesskit_unix introduces a license/build problem report exact crate and use the minimal non-unix adapter for now with a documented feature flag).
- [x] New `src/accessibility.rs`: pure mapping `build_tree_update(a11y: &ayas_scene::a11y::SceneA11yNode, scale: f64, focused: Option<SceneNodeId>) -> accesskit::TreeUpdate` (or `AccessibilityModel` with root NodeId(0), children; node ids mapped deterministically from SceneNodeId u64 -> NodeId; roles: button->Button, link->Link, heading->Heading, textbox->TextInput (multiline -> MultilineTextInput), searchbox->SearchInput, combobox->ComboBox, list->List, listitem->ListItem, img->Image, nav->Navigation, main->Main, header->Header, footer->Footer, section/form/generic->GenericContainer (skip nodes with empty label? keep structure), label->Label; name from a11y name, value from a11y value, bounds physical = logical rect * scale (document), states: focusable + focused flag, disabled/expanded/checked/selected mapped from SceneA11yNode.states, hidden excluded by scene; actions: button/link -> Click (and Focus where focusable), textbox -> SetValue? + Focus; tree update includes focus node id when focused, children list, root; ignore nodes with zero-size/empty role if needed; deterministic order). Unit tests in `tests/accessibility.rs`: card with heading/button/input/list -> accesskit roles/names/bounds scaled/actions/focus; focused node marked; aria-hidden excluded; empty/unlabeled nodes handled.
- [x] Host integration: create accesskit_winit adapter with the event loop/window (inspect accesskit_winit 0.34 API for winit 0.30; likely `Adapter::with_event_loop_proxy(&event_loop, ...)` or `Adapter::new(window, ...)`; wire its user event / process_event(&WindowEvent); integrate with winit `ApplicationHandler<UserEvent>` if needed). Forward every window event to adapter.process_event; after each render (and focus change) if adapter is active (or unconditionally check) call adapter.update_if_active(|| build_tree_update(&scene_a11y, scale, focused)); handle ActionRequested events from AccessKit (Click -> synthesize click Event on target; Focus -> set focus); requests initial tree update. If no AT-SPI bus in the container, adapter creation must not panic (degrade gracefully; print a single warning; smoke exit 0). Extend `window_smoke` to create/update the adapter and print `a11y: tree nodes=N` evidence.
- [x] Files <=600 lines; host gate compiles accesskit deps; Docker window smoke passes (report whether accesskit_unix connected/errored gracefully).

### S62-002: Focus traversal, activation and `TextEdit` with selection/IME

| Field | Value |
| --- | --- |
| **Ticket ID** | S62-002 |
| **Title** | Focus manager (Tab/Shift+Tab order from `focus_order`, click focus, Enter/Space click activation), `DesktopApp` gains `on_focus(Option<SceneNodeId>)` and `on_node_event(SceneNodeId, &Event)` default forwarding; `TextEdit` buffer with cursor/selection, key handling (chars, Backspace/Delete, arrows, Home/End, Enter, select-all), Input/IME commit; tests |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | Notes app needs typing/selection/focus; keyboard activation for buttons; no text editing model yet |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `DesktopApp` trait grows (with default methods so existing impls compile): `fn on_focus(&mut self, _focus: Option<SceneNodeId>) {}`, `fn on_node_event(&mut self, _node: SceneNodeId, event: &Event) { self.on_event(event); }` (pointer/keyboard events dispatch: pointer events hit-tested via scene `hit_test` against current layout -> target node id; key events target focused node; both call on_node_event; keep on_event called via default chain). Host tracks `focus: Option<SceneNodeId>` and a `FocusState` (order snapshot updated each render): Tab / Shift+Tab move through `focus_order` (using `next_focus` wrap; modifiers shift from event payload), clicking a focusable node focuses it (on_focus callback), clicking non-focusable clears? define: keeps focus unless another focusable; Enter or Space (`"enter"`, `" "`? key names from input mapper: "enter", "space") on a focused button/link synthesizes a click event targeted at that node (Pointer at node center, button 0, kind "click") and delivers it; Escape clears focus (configurable? keep simple). Pure `FocusManager` struct testable without a window: `update_order(&[SceneNodeId])`, `focus`, `handle_key(&Event, a11y/interactive info) -> FocusAction { Changed(Option<SceneNodeId>), Activate(SceneNodeId), None }`.
- [x] New `src/text_edit.rs`: `TextEdit { value, cursor_char_idx?, selection anchor }` (use char indices or byte boundaries; document; simple ASCII/UTF-8 char-safe using Vec<char> or byte boundary helpers): `new`, `value()`, `set_value`, `insert(&str)` replacing selection, `backspace`, `delete_forward`, `move_left/right(extend: bool)`, `move_home/end(extend)`, `select_all`, `clear`, `selection_range() -> Option<(usize, usize)>`, `cursor()`, `composition: Option<String>` for IME preedit (`start_composition`, `update_composition`, `commit_composition`, `cancel_composition`), `handle_event(&Event) -> bool` handling keydown names (Backspace, Delete, ArrowLeft, ArrowRight, Home, End, Enter -> insert newline or ignore if single line via `single_line` flag, Escape cancels composition, printable single-char key inserts; ctrl/meta+a selects all, ctrl+left/right word jump optional), input payloads (value replacement semantics: insert payload text at cursor replacing selection or if payload looks like full field value? define: WindowEvent Ime::Commit arrives as Event kind "input" payload Input{value}; treat as insert text at selection, NOT replace whole field; document), composition events: `composition` payload updates preedit; IME preedit not inserted until commit. Tests: typing inserts chars, cursor moves, selection replacement, backspace/delete at start/end, home/end, shift+arrow selection, ctrl+a select all, UTF-8 multibyte char safety, composition update/commit/cancel, single_line Enter ignored, EventPayload Key modifiers handled.
- [x] Integrate TextEdit focus/typing into the desktop host event dispatch only through `DesktopApp` callbacks (host does not own app text); ensure keydown "key" payloads from winit carry named keys as expected (input mapper already maps Named keys lowercase; add mapping for space -> "space" so TextEdit treats it as character space, or TextEdit handles "space" as ' '; document).
- [x] Tests for FocusManager/Dispatch: order update, Tab cycles forward/backward with shift, Enter activates focused node and clears/queues focus action, click focus, Escape clears; node event targeting pointer hit test mock; files <=600 lines.

### S62-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S62-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m4/sprint-62.json`, records Docker smoke evidence, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M4.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-62.json` exits 0 on the VM (12 gates).
- [x] Docker window smoke passes and prints the a11y tree evidence.
- [x] The report file is committed on `main`; `PLAN-M4.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(desktop): accesskit tree, focus traversal and text editing (p0)

- S62-001: accesskit adapter and a11y tree mapping
- S62-002: focus manager, activation and TextEdit with selection/IME
- S62-003: gate report artifacts/m4/sprint-62.json"
```
