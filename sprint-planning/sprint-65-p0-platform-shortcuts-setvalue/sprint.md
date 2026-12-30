# Sprint 65: P0 Desktop platform services, shortcuts and a11y SetValue

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Desktop platform services, shortcuts, a11y SetValue |
| **Sprint Goal** | Give desktop apps a real `Platform` (clipboard, validated open_url, notify best effort, raw window handle, theme mode), app-level keyboard shortcuts checked before focus handling, and AccessKit `SetValue` delivery to `DesktopApp::on_node_value` |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.1.md`; M4 audit 2026-12-29 (FR-P2, FR-P4, a11y SetValue gap) |
| **Depends On** | Sprints 56-64 |
| **Status** | ✅ Complete, commit 3cb1e71 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered unless every ticket is complete.**

## Health Check Commands

`cargo xtask ci --report artifacts/m4/sprint-65.json` (twelve gates; subagent runs the
quick profile plus `cargo xtask ci --report /tmp/sprint-65-retry.json`). Docker checks:
`tools/m4-vm/m4-docker.sh --xvfb sh -c 'cd /work/ayas && cargo run -p ayas-desktop --features window-tests --bin window_smoke'`,
`tools/m4-vm/m4-docker.sh --xvfb sh -c 'cd /work/ayas && cargo run -p desktop-notes --features smoke --bin notes_smoke'`,
and the platform Docker test described in S65-001.

## Tickets

### S65-001: Real DesktopPlatform and platform handoff

| Field | Value |
| --- | --- |
| **Ticket ID** | S65-001 |
| **Title** | Real `DesktopPlatform`: clipboard, open_url, notify, raw handles, theme mode; host passes it to `DesktopApp::on_platform` |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | M |
| **Source Finding** | FR-P2 (URL opening), FR-P4 (native handle), audit item 4 |
| **Status** | ✅ Complete |

#### Context

`crates/ayas-desktop/src/platform.rs` returns `unsupported(...)` for clipboard, notify and
open_url, `raw_handle()` is `None` and theme is hard-coded `ThemeMode::Light`. The host
never creates a `DesktopPlatform` and `DesktopApp` has no way to use platform services.

#### Acceptance Criteria

- [x] `DesktopPlatform` becomes a cloneable handle (`Clone + Send + Sync`, `Arc` inner) built by the host in `Desktop::initialize` once the window and surface exist. Inner state: `Arc<winit::window::Window>` (winit is `Send + Sync`; assert with a compile-time check), theme mode (updated from `window.theme()` at start and on `WindowEvent::ThemeChanged`), capabilities.
- [x] `capabilities()` reports pointer, hover, ime, clipboard, notifications, open_url true (read `ayas_platform::Capabilities` fields; only set fields that exist), `theme()` returns the current mode, `safe_area()` default.
- [x] Clipboard: add `arboard` (default-features = false; confirm license passes `cargo deny`; if it fails deny, use `xclip`/`xsel` fallback only if a real alternative passes) and implement `clipboard_get`/`clipboard_set`; map failures to `PlatformError::Unsupported` (or the closest existing variant) without panicking.
- [x] `open_url`: pure `validate_open_url(&str) -> Result<(), PlatformError>` accepting only `http`, `https` and `mailto` (reject empty, relative, `file:`, `javascript:`, control characters, whitespace-only); dispatch spawns `xdg-open <url>` with stdin/stdout/stderr null and does not wait; missing binary returns an error, never panics. Unit tests for validation.
- [x] `notify`: best-effort spawn of `notify-send <title> <body>`, error when the binary is missing; unit test for argument validation if a pure helper exists.
- [x] `raw_handle()` returns `Some(&DesktopHandles)` where `DesktopHandles` (public, documented) holds at least `window: Arc<winit::window::Window>`; include `device`/`queue` if `SurfaceContext` already exposes them publicly without new plumbing. Unit test that the handle type is accessible via `Platform::raw_handle` (use `MockPlatform::with_raw_handle` style if a real window cannot be built in a unit test; the real path is checked in Docker).
- [x] `DesktopApp` gains `fn on_platform(&mut self, _platform: DesktopPlatform) {}` (documented). Host calls it after the platform is built and before the first `render`. Host keeps a copy for theme updates; `ThemeChanged` updates the mode and requests redraw.
- [x] Docker check: add `crates/ayas-desktop/tests/platform_docker.rs` or a feature-gated test (`platform-tests`) that runs under Xvfb and proves clipboard set/get roundtrip through `DesktopPlatform` (or through the same arboard code path if a windowless unit is used) and prints a line the orchestrator can record. Docker run must exit 0.
- [x] `cargo fmt --all`, `cargo test -p ayas-desktop`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check` pass.

### S65-002: Shortcut registry and on_shortcut

| Field | Value |
| --- | --- |
| **Ticket ID** | S65-002 |
| **Title** | `Shortcut`/`ShortcutMap` (parse, exact modifier match, repeat ignored), `DesktopApp::{shortcuts, on_shortcut}`, host checks shortcuts before focus handling |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | M |
| **Source Finding** | FR-P2 (shortcuts), audit item 3 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] New `crates/ayas-desktop/src/shortcut.rs`: `ShortcutModifiers { ctrl, shift, alt, meta }`, `Shortcut { key: String, modifiers }`, `Shortcut::parse("ctrl+shift+s") -> Result<Shortcut, ShortcutError>` (case-insensitive, `+`-separated, final token key; accept letters, digits, f1-f12, enter, escape, tab, space, backspace, delete, arrows; reject empty/duplicate modifiers/unknown tokens), canonical `Display` roundtrip, `ShortcutBinding { id: String, shortcut: Shortcut }`, `ShortcutMap::new(Vec<ShortcutBinding>)`, `ShortcutMap::match_event(&ayas_core::Event) -> Option<&str>`.
- [x] Match rules: only `keydown` events without `repeat`; modifiers must match exactly (ctrl+n does not match ctrl+shift+n, n does not match ctrl+n); key comparison normalises to lowercase from `EventPayload::Key`. Tests cover parse errors, roundtrip, exact modifier match, repeat and keyup ignored, unknown key ignored, duplicate binding first wins (document).
- [x] `DesktopApp` gains `fn shortcuts(&self) -> Vec<ShortcutBinding> { Vec::new() }` and `fn on_shortcut(&mut self, _id: &str) -> bool { false }` (documented, default no-op).
- [x] Host: keep a `ShortcutMap` refreshed from `app.shortcuts()` each redraw (or before dispatch); in `dispatch_event`, on a keydown event, if a shortcut matches call `app.on_shortcut(id)`; when it returns true skip focus traversal and node dispatch, request redraw; when false fall through to existing behaviour. Existing Tab/Enter/Space/Escape handling must be unaffected for plain keys.
- [x] Tests: `ShortcutMap` unit tests; host-level test through a pure helper (extract `resolve_shortcut(map, event) -> Option<String>` or similar) showing shortcut precedence over activation and fallthrough on false. `cargo test -p ayas-desktop` passes.

### S65-003: AccessKit SetValue delivered to the app

| Field | Value |
| --- | --- |
| **Ticket ID** | S65-003 |
| **Title** | Handle `accesskit::Action::SetValue` (and reject other data safely): `DesktopApp::on_node_value(node, &str) -> bool`; notes app applies it |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | S |
| **Source Finding** | Audit item 2 (textbox advertises SetValue but host ignores it) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `accessibility.rs`: extend the pure action mapping so an `ActionRequest` with `Action::SetValue` and a string `ActionData` yields `SetValue(String)`; non-string data or unsupported actions return `None` (never panic). Existing Focus and Click mappings keep working; update the existing mapping test accordingly.
- [x] `DesktopApp` gains `fn on_node_value(&mut self, _node: SceneNodeId, _value: &str) -> bool { false }` (documented).
- [x] Host `accessibility_action`: on SetValue look up the scene node (via a11y tree as Focus/Click do), call `app.on_node_value(node, value)`; if true request redraw; if false ignore. No panic on unknown node.
- [x] `examples/desktop-notes/src/app.rs`: implement `on_node_value` for the title and body fields (replace the note text, sync `TextEdit` buffers to the new value, save, return true), and add a test for the logic without a window (call the app method directly after setting up a store with a note and a scene-mapped node id, or factor the value application into a pure helper tested directly).
- [x] Unit tests for action mapping (Focus, Click, SetValue, wrong data, unsupported action), host compile, `cargo test -p ayas-desktop` and `cargo test -p desktop-notes` pass.

### S65-004: Gate green, Docker smokes, report committed

| Field | Value |
| --- | --- |
| **Ticket ID** | S65-004 |
| **Title** | Orchestrator runs the full gate (`artifacts/m4/sprint-65.json`), Docker window_smoke, notes_smoke and dbus-run-session window smoke, records evidence, commits and records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | PLAN-M4.1 rules |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-65.json` exits 0 (12 gates).
- [x] Docker `window_smoke` and `notes_smoke` exit 0; `dbus-run-session -- window_smoke` prints `a11y: tree nodes=2` and no `adapter inactive` warning; platform Docker test exits 0.
- [x] Report committed; `PLAN-M4.1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(desktop): platform services, shortcuts and a11y SetValue (p0)

- S65-001: real DesktopPlatform and on_platform handoff
- S65-002: shortcut registry and on_shortcut dispatch
- S65-003: AccessKit SetValue to on_node_value
- S65-004: gate report artifacts/m4/sprint-65.json"
```
