# Sprint 71: P0 Exemplar v2 and evidence

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Exemplar v2 and evidence |
| **Sprint Goal** | Make `examples/desktop-notes` a real runnable app (`notes` binary) with fiber signals, search, responsive scrolling layout; prove real window interaction under Xvfb with xdotool (typing, shortcuts, persistence) and capture a PNG screenshot as an artifact |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch) |
| **Source** | `sprint-planning/PLAN-M4.1.md`; M4 audit 2026-12-29 (items 1 and 7: signals, search, responsive scroll, screenshot artifact, evidence) |
| **Depends On** | Sprints 65-70 |
| **Status** | ✅ Complete, commit 1621be5 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered unless every ticket is complete.**

## Health Check Commands

`cargo xtask ci --report artifacts/m4/sprint-71.json`. Docker smokes: window_smoke, notes_smoke, GPU tests, the new notes interaction script.

## Tickets

### S71-001: Notes app binary, fiber signals, search and responsive layout

| Field | Value |
| --- | --- |
| **Ticket ID** | S71-001 |
| **Title** | `src/main.rs` (`notes` default bin, `run_with_options`), signal-backed search state with a search input that filters the note list, sidebar list `flex-1 min-h-0` (no fixed height) and tests at two window sizes |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | M |
| **Source Finding** | Audit item 1 (signals, search, fixed 460 px height; README says `cargo run -p desktop-notes` but no bin exists) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `examples/desktop-notes` gains `src/main.rs`: `fn main() -> Result<(), Box<dyn std::error::Error>>` running `NotesApp::from_environment()` through `ayas_desktop::run_with_options` with `DesktopOptions { title: "Ayas Notes".into(), width: 900, height: 560, ..Default::default() }` (no `unwrap`/`expect`); `[[bin]] name = "notes"` with `default-run = "notes"` so `cargo run -p desktop-notes` works (inside Docker: `cargo run -p desktop-notes` under `--xvfb`).
- [x] Signals: `NotesApp` stores its search query in an `ayas::Signal<String>` (created with `signal(String::new())`, `use ayas::prelude::*`; verify signals work outside a component on native: a short test in the example proves the signal set/get and that render reflects the new value). `status` text may stay plain but the rendered note list must be derived from `store.filtered(&query.get())`.
- [x] Search UI: a text input `id="search"` (class `border rounded p-2`, value from the query signal) above the note list; the focused field routing (TextEdit) includes this third field so typing updates the signal and filters the visible note buttons; clearing the query shows all notes. Selecting/filtering keeps the selected note in the editor (document behaviour). Tests: typing into the search field through `on_node_event` key events filters the rendered buttons; filtering with no match shows zero note buttons while the editor still shows the selected note.
- [x] Layout: sidebar container `flex flex-col h-full` (or equivalent), note list `flex-1 min-h-0 overflow-y-auto gap-2 flex flex-col` without any fixed `h-[460px]`; verify `min-h-0` (or `min-h-[0px]`) lowers natively (add the class to the native lower/utility if missing, tested). Layout test with 30 notes at 900x560 and 640x420: the list rect fits inside the window, the note content overflows the list (max_offset > 0), and the editor/delete button stay inside the window in both sizes.
- [x] notes_smoke still exits 0; report the new RGBA checksum (menu changes UI, checksum changes). `cargo test -p desktop-notes` passes; clippy clean; files <= 600 lines.

### S71-002: Xvfb interaction smoke with xdotool and PNG screenshot

| Field | Value |
| --- | --- |
| **Ticket ID** | S71-002 |
| **Title** | Docker image gains xdotool/x11-apps/python3; scripted real-window interaction (open app, click/type with xdotool, verify notes JSON, capture xwd -> PNG via a stdlib converter) and `m4-docker.sh --copy` to retrieve the PNG |
| **Priority** | P0 |
| **Type** | Test / DevOps |
| **Estimated Effort** | M |
| **Source Finding** | Audit items 1 and 7 (no interaction smoke, no screenshot artifact) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `tools/m4-vm/Dockerfile` adds `xdotool x11-apps python3` (minimal, no recommends) and rebuild succeeds (`docker build -t ayas-m4-env:latest -f tools/m4-vm/Dockerfile tools/m4-vm`); document the rebuild command in `tools/m4-vm/README.md`.
- [x] `tools/m4-vm/m4-docker.sh` accepts a repeatable `--copy <container-path>:<host-path>` option (before the command) and copies each file out with `docker cp` before cleanup; existing invocations (`--xvfb sh -c ...`) keep working. Unit-verified by using it for the PNG (below).
- [x] `tools/m4-vm/xwd_to_png.py`: stdlib-only converter from XWD (truecolour 24/32 bpp, ZPixmap, as produced by `xwd -root -silent`) to PNG (zlib + struct, RGB/RGBA 8-bit); refuses unknown headers with a clear message; tested by the interaction run producing a valid PNG (check PNG signature and dimensions with python).
- [x] `tools/m4-vm/notes-interaction.sh` run inside the container under Xvfb: launches `/work/m4-target/debug/notes` (built first by the caller or inside) with `AYAS_NOTES_FILE=/tmp/notes-it.json` (fresh file), waits for the window (`xdotool search --sync --name "Ayas Notes"`), activates it, uses keyboard (`xdotool key ctrl+n`, `xdotool type "Interaction test"`, click or Tab into the body and type a second line, `xdotool key ctrl+s`? no save shortcut needed, autosave), then verifies `/tmp/notes-it.json` contains "Interaction test" and the body text, prints `notes-interaction: json ok notes=N`, then captures the root window with `xwd -root -silent -out /tmp/notes.xwd`, converts to `/tmp/notes-screenshot.png`, prints `notes-interaction: screenshot bytes=N size=WxH`, kills the app and exits 0. Coordinates for clicks must be derived from the deterministic 900x560 layout; prefer keyboard (Ctrl+N creates a note, type into the focused field, Tab to body) over pixel clicks where possible. Debug the script in Docker until it passes reliably (run it twice).
- [x] Orchestrator runs it via `tools/m4-vm/m4-docker.sh --xvfb --copy /tmp/notes-screenshot.png:$TMPDIR/notes-screenshot.png sh -c '...'`; the PNG lands on the VM outside the repo; record path, bytes and dimensions.

### S71-003: Gate green, Docker runs, report committed

| Field | Value |
| --- | --- |
| **Ticket ID** | S71-003 |
| **Title** | Orchestrator runs the full gate (`artifacts/m4/sprint-71.json`), all Docker runs (window_smoke, notes_smoke, GPU tests, notes interaction), commits screenshot + evidence, records hash |
| **Priority** | P0 |
| **Type** | DevOps |
| **Effective Effort** | XS |
| **Source Finding** | PLAN-M4.1 rules |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m4/sprint-71.json` exits 0 (12 gates).
- [x] Docker window_smoke, notes_smoke, GPU tests and notes interaction all exit 0; outputs recorded.
- [x] `artifacts/m4/notes-screenshot.png` committed; `artifacts/m4/evidence.md` written with the exact recorded outputs (sprints 65-71); report committed; `PLAN-M4.1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(examples): runnable notes app with signals, search and Xvfb interaction evidence (p0)

- S71-001: notes binary, signal search and responsive sidebar
- S71-002: xdotool interaction smoke, xwd to PNG converter and --copy
- S71-003: gate report artifacts/m4/sprint-71.json, screenshot and evidence"
```
