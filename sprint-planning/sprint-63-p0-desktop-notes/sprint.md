# Sprint 63: P0 Exemplar native notes app (same `rsx!`)

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Native notes exemplar |
| **Sprint Goal** | `examples/desktop-notes`: a winit desktop notes app written with the same `rsx!` + signals, notes persisted to a file, list/create/select/edit/delete with keyboard and mouse, rendered by scene + GPU; unit tests for the note store and a deterministic two-frame smoke (headless render + Docker Xvfb screenshot/checksum) |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.md`; PRD M4 exit (native notes app on Linux, same `rsx!`) |
| **Depends On** | Sprints 57-62 |
| **Status** | ✅ Complete, commit c3585ec |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered unless every ticket is complete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m4/sprint-63.json`. Exemplar smoke in Docker:
`tools/m4-vm/m4-docker.sh --xvfb sh -c 'cd /work/ayas && cargo run -p desktop-notes --features smoke --bin notes_smoke'`.

## Tickets

### S63-001: Notes model, file store and pure app logic

| Field | Value |
| --- | --- |
| **Ticket ID** | S63-001 |
| **Title** | `examples/desktop-notes` crate (workspace member): `Note { id, title, body }`, `NoteStore` load/save JSON file (`AYAS_NOTES_FILE` override, default `notes.json` in cwd, atomic temp+rename, graceful on missing/corrupt), CRUD + select + filter/search; pure tests |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | M |
| **Source Finding** | Exemplar app absent; notes logic must be testable headlessly |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `examples/desktop-notes` added to workspace members (`examples/*` glob in root Cargo.toml), package `desktop-notes` (publish=false), deps: `ayas` (with a new `desktop`? no; app uses `ayas::prelude::*` for rsx/signals and `ayas_desktop` + `ayas_core` directly), `ayas-desktop`, `ayas-scene`, `ayas-style`, `serde`, `serde_json`. Layer gate ignores examples (xtask deps reads workspace packages; ensure DEPS gate passes with examples member: layer() returns None for non-ayas names; verify).
- [x] `src/model.rs`: `Note { id: u64, title: String, body: String }`, `NoteStore { notes: Vec<Note>, selected: Option<u64>, next_id: u64, path: Option<PathBuf> }` with `new(path)`, `load(path) -> NoteStore` (missing file -> empty; invalid JSON -> empty + `load_error: Option<String>` field? document; keep previous file untouched), `save() -> io::Result<()>` (atomic write temp in same dir + rename; no unwrap), `add(title) -> u64` (creates note with body "", selects it, bumps next_id), `select(id)`, `selected_note() -> Option<&Note>`, `selected_note_mut()`, `set_title(id, &str)`, `set_body(id, &str)`, `delete(id) -> Option<Note>` (adjusts selection to next/previous note), `filtered(query) -> Vec<&Note>` (case-insensitive title/body contains), `len/is_empty`. JSON format `{ "notes": [ { "id":1, "title":"...", "body":"..." } ] }`; `next_id` recomputed as max+1 on load; document. Save called after mutations by the app (or store autosaves when path is Some; choose autosave with error captured in `last_error: Option<String>` and expose `take_error`; document).
- [x] Tests `examples/desktop-notes/tests/store.rs` (or inline): load missing -> empty; save+load roundtrip (tempdir via std::env::temp_dir + unique name, cleanup); corrupt JSON -> empty with error recorded and original file preserved; add/select/edit/delete/selection adjustment; filter case-insensitive; delete selected last note selects previous; atomic save leaves no temp files; next_id stable across reload.

### S63-002: Notes UI with `rsx!`, desktop app wiring and smoke

| Field | Value |
| --- | --- |
| **Ticket ID** | S63-002 |
| **Title** | `NotesApp` implementing `DesktopApp` with `rsx!` UI (header, sidebar note list, editor with title input and body textarea, buttons New/Delete, status line), keyboard (Tab focus, Enter/Space activate, typing via TextEdit for focused field), mouse selection, reactive signals; `notes_smoke` bin (feature `smoke`) renders two frames headlessly through the real host and prints checksums; Docker Xvfb run + screenshot artifact |
| **Priority** | P0 |
| **Type** | Feature |
| **Effective Effort** | L |
| **Source Finding** | PRD M4 exit: native notes app on Linux using the same `rsx!` |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `src/app.rs`: `NotesApp { store: NoteStore, edits: HashMap<u64, TextEdit> or single active edit state, dirty: bool, ... }` implementing `DesktopApp`: `render(&mut self) -> Node` builds the UI with `rsx!` (`use ayas::prelude::*;`): root `<main class="flex h-full bg-[#f8fafc] text-[#0f172a]">`; sidebar (`w-[260px] bg-[#e2e8f0] p-3 gap-2 flex flex-col`) with "Notes" heading, New button (`id="new-note"`), list of note buttons (`id` per note `note-{id}`, `data-note-id`, title text, selected style), editor (`flex-1 p-4 gap-3 flex flex-col`) with title input (`id="note-title"`), body textarea (`id="note-body"`), Delete button (`id="delete-note"`), status line showing note count/selected or last error. Use classes supported by ayas-style native lowering (p-3, gap-2, flex, flex-col, flex-1, w-[260px], bg-[#...], text-[#...], rounded, rounded-lg, border, font-bold, text-lg etc; verify with `compile_native` warnings empty or minimal; document unsupported ones). Text nodes inside inputs must show current value (the scene text op renders the value string; TextEdit cursor not drawn, acceptable for v1, documented).
- [x] Behaviour through `DesktopApp` callbacks: `on_node_event(node, event)`: pointerdown on note button selects note; click on New adds note; click Delete deletes selected; pointerdown on title/body focuses that field (host focus handles; app tracks which TextEdit is active via `on_focus` mapping node id -> field using scene node ids? Node ids are assigned at scene build; simpler: app tracks focus by node id received in `on_focus` and event targeting via `on_node_event` node id; but node ids change per render (pre-order allocation) — use stable identity via `data-field`/`id` attributes? DesktopApp callbacks give SceneNodeId, not attrs. Provide a small `FocusState`/app-side mapping by matching node id from the last rendered scene? The host already tracks focus by SceneNodeId and delivers key events to focused node; app can map ids by looking up its last built a11y/scene? Simplest robust approach: the app renders and immediately after render stores a mapping from field to SceneNodeId? The host does not return scene ids to the app. Alternative: `DesktopApp` gains an optional `fn on_scene(&mut self, scene: &Scene)` default no-op called after build_scene_data, so apps can resolve ids from attrs (id/data-*). Add this default method to DesktopApp (host calls it each render). Then NotesApp stores `title_node`, `body_node`, `new_node`, `delete_node`, note_nodes map from scene attrs; focus callback compares; key events route TextEdit to active field. This is a host API addition — implement it in ayas-desktop (small, tested) as part of this sprint and document.`)
- [x] Keyboard editing: active field TextEdit handles keydown events (typing characters, backspace, arrows, selection, ctrl+a) and updates store (title/body) + autosave + dirty redraw; IME input events (kind "input") insert text; Enter in title moves to body? keep simple: Enter ignored in single-line title, inserts newline in body. Tab handled by host focus traversal (moves focus between New/list/title/body/Delete); Enter/Space on focused button activates click (host synthesizes). Mouse: clicking a note button selects; clicking fields focuses them.
- [x] `src/bin/notes_smoke.rs` (feature `smoke = []`, `[[bin]] required-features`): runs the real desktop host with `NotesApp` using a temp notes file and `DesktopOptions { width: 900, height: 560, max_frames: Some(2), title: "Ayas Notes" }`, prints after run `notes_smoke: frames_rendered=2 status=presented notes=N` and a line `notes_smoke: scene checksum=<hex>` computed from the display list stable hash (app exposes `last_display_checksum`? simpler: smoke runs `build_scene_data` equivalent headlessly with ayas_scene/ayas_gpu `render_frame_to_rgba` at 900x560 and prints `rgba checksum` via ayas_gpu::checksum_rgba) — both window smoke and headless render checksum printed. Exit 0.
- [x] Unit tests for app logic that do not need a window: `NotesApp::handle_action(Action)` pure helpers for new/select/delete/edit apply store changes and produce expected UI node titles; scene build of `NotesApp::render` with a theme (built-in default theme or Theme with tokens for the hex arbitrary classes; arbitrary colors parse via `bg-[#e2e8f0]` -> Color parse supports hex; verify `compile_native` warnings list and assert no unknown classes) yields a11y tree with buttons named "New note", note titles, Delete and textboxes; text_edit routing unit test.
- [x] Docker run: `tools/m4-vm/m4-docker.sh --xvfb sh -c 'cd /work/ayas && cargo run -p desktop-notes --features smoke --bin notes_smoke'` passes and prints the lines; capture a screenshot proof: inside Docker use `import -window root` (ImageMagick not installed?) or `xwd` (x11-apps?) — if no tool, skip screenshot and record the headless RGBA checksum + window presented status; document.
- [x] Host gate `cargo xtask ci --report /tmp/sprint-63-retry.json` 12 gates green (examples build in clippy/test gates; keep files <=600 lines, split modules; docs on public items where required; examples may allow missing docs? workspace lints deny missing_docs apply to examples too — add module docs or `#![allow(missing_docs)]` in example crate with comment).

### S63-003: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S63-003 |
| **Title** | Orchestrator runs `cargo xtask ci --report artifacts/m4/sprint-63.json`, records Docker smoke + checksum evidence, commits, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | Program rules (PLAN-M4.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-63.json` exits 0 on the VM (12 gates).
- [x] Docker `notes_smoke` passes with real output captured (frames, checksums, notes count).
- [x] The report file is committed on `main`; `PLAN-M4.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(examples): native notes app with rsx and desktop host (p0)

- S63-001: notes model, file store and tests
- S63-002: NotesApp UI, TextEdit routing and notes_smoke
- S63-003: gate report artifacts/m4/sprint-63.json"
```
