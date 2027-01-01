# Sprint 76: P0 Android text and IME

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Android text and IME |
| **Sprint Goal** | Make text entry work on Android: focusable text field in the smoke app, soft keyboard shown and hidden from the host with editor info, hardware key events mapped to Ayas key events, IME text state and actions routed to `TextEdit` with caret and selection decorations, and state persisted and verified on redroid15 |
| **Duration Estimate** | ~2 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (writer subagent batch) |
| **Source** | `sprint-planning/PLAN-M5.md` sprint 76; PRD section 7.9 FR-P3 |
| **Depends On** | Sprint 75 |
| **Status** | ✅ Complete, commit e8ea411 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

- `cargo xtask ci --report artifacts/m5/sprint-76.json` (twelve gates)
- `cargo clippy -p ayas-android --target aarch64-linux-android -- -D warnings`
- `ANDROID_NDK_HOME=/opt/data/android/android-ndk-r27c CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$PWD/tools/android/ndk-linker.sh cargo build -p ayas-android --features smoke --target aarch64-linux-android`
- `tools/android/build-apk.sh /opt/data/cache/scratch/ayas-android-debug.apk` (native host signing, under a minute)
- `tools/android/adb.sh install|launch|clear|logcat|screencap` plus `docker exec android-build /work/sdk/platform-tools/adb -s 172.17.0.4:5555 shell input ...`

## Sprint Goal Statement

Sprint 75 delivered the host loop, touch, focus and damage redraw. Mobile UI is not
usable without text entry: tapping an input must focus it, raise the soft keyboard
with the right editor info, receive IME text states and actions, and accept hardware
key events from a Bluetooth keyboard or `adb shell input text`. The shared
`ayas_native::text_edit::TextEdit` already implements the edit model, selection,
composition and caret/selection decorations; this sprint wires it to Android and
proves the result on redroid15 by driving the LatinIME keyboard and hardware keys.

## Environment context (verified 2026-12-31)

- Repo `/opt/data/workspace/ayas`, branch `main` at `9590ee8`. Read
  `sprint-planning/PLAN-M5.md`, this file, `docs/dev-charter.md`,
  `crates/ayas-android/src/{host.rs,smoke.rs,touch.rs,lib.rs}`,
  `crates/ayas-native/src/{lib.rs,text_edit.rs,text_edit/decorations.rs,shortcut.rs,focus.rs}`,
  `examples/desktop-notes/src/app.rs` (field focus, `field_decorations`, id mapping),
  `crates/ayas-desktop/src/host.rs` (dispatch_event key path) and
  `crates/ayas-desktop/src/input.rs` (key names and modifiers).
- `android-activity 0.6.2` native_activity API (registry path
  `/opt/data/home/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/android-activity-0.6.2`):
  `AndroidApp::{show_soft_input(show_implicit: bool), hide_soft_input(hide_implicit_only: bool),
  text_input_state() -> input::TextInputState, set_text_input_state(state),
  set_ime_editor_info(input_type: input::InputType, action: input::TextInputAction,
  options: input::ImeOptions), input_events_iter()}`.
  `input::TextInputState { text: String, selection: TextSpan { start, end },
  compose_region: Option<TextSpan> }` (char indices, clamp to text);
  `input::TextInputAction::{Unspecified, None, Go, Search, Send, Next, Done, Previous}`;
  `input::InputType::TYPE_CLASS_TEXT` (bitflags; also TYPE_TEXT_VARIATION_NORMAL,
  TYPE_TEXT_FLAG_NO_SUGGESTIONS etc.); `input::ImeOptions::empty()`.
  `InputEvent::{MotionEvent, KeyEvent, TextEvent(TextInputState), TextAction(TextInputAction)}`.
  `KeyEvent::{action() -> KeyAction::{Down, Up, Multiple}, key_code() -> Keycode,
  meta_state(), device_key_character_map(device_id) -> KeyCharacterMap}`; `Keycode`
  has variants like `A`..`Z`, `Num0`..`Num9`, `Space`, `Enter`, `Del`, `Backspace`,
  `DpadLeft/Right/Up/Down`, `MoveHome/MoveEnd`, `Escape`, `ShiftLeft/Right`, etc.
  Check `src/input.rs` for exact names and `KeyCharacterMap::get` / `meta_state` flags.
- redroid15 (720x1280, 320 dpi, logical 360x640) has the AOSP LatinIME
  (`ime list -s` = `com.android.inputmethod.latin/.LatinIME`, default IME set).
  `dumpsys input_method | grep -E "mInputShown|mServedView|mCurMethodId"` shows
  keyboard state. Soft keyboard may stay hidden when the device thinks a hardware
  keyboard is present; in that case try
  `adb shell settings put secure show_ime_with_hard_keyboard 1` and relaunch, and
  record the exact `dumpsys` output. `adb shell input text hello` sends key events;
  `adb shell input keyevent KEYCODE_...` sends hardware keys.
- Tools: `tools/android/build-apk.sh` signs on the host with the arm64 JRE
  (`/opt/data/android/jre/bin/java`) and `apksigner.jar`, about a minute in total;
  `tools/android/adb.sh` has install (retries after uninstall on signature mismatch),
  launch, clear, logcat, screencap. Manifest `crates/ayas-android/android/AndroidManifest.xml`
  is `dev.arcaned7.ayas.spike`; add `android:debuggable="true"` so
  `adb shell run-as dev.arcaned7.ayas.spike cat files/state.json` works.
- The host currently logs `android_lifecycle:`, `android_frame:`, `android_focus:`,
  `android_smoke:` lines and uses `ayas_native::host_render::render_surface` with
  `DisplayList::scaled` at density scale. Focus changes only mark redraw via input;
  make sure focus changes and app state changes from key/text events request a
  redraw.

## Tickets

### S76-001: IME and key wiring in the Android host

| Field | Value |
| --- | --- |
| **Ticket ID** | S76-001 |
| **Title** | Soft input show/hide, editor info, key event mapping, IME text state and action events |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | L |
| **Status** | 🔄 Planned |

#### Design

- Extend `ayas_native::NativeApp` with two optional defaulted hooks: `fn wants_soft_input(&self) -> bool { false }`
  (whether a focused text field needs the on-screen keyboard) and
  `fn on_data_dir(&mut self, _path: &std::path::Path) {}` (called once by native
  hosts that know a writable app data directory). Document both; existing apps
  compile unchanged.
- Host loop (`crates/ayas-android/src/host.rs`, split into `host.rs` + a new
  `ime.rs` module if needed to stay under 600 lines):
  - After focus updates and after dispatching events, compare
    `app.wants_soft_input()` with the last applied state: on false -> true call
    `app_handle.set_ime_editor_info(InputType::TYPE_CLASS_TEXT, TextInputAction::Done, ImeOptions::empty())`
    then `show_soft_input(true)`; on true -> false call `hide_soft_input(false)`;
    log `android_lifecycle: soft_input=true|false`.
  - On input: `InputEvent::KeyEvent(key)` -> map Down/Up to `keydown`/`keyup`
    `EventPayload::Key { key, code, repeat, modifiers }` where modifiers come from
    meta state (shift/ctrl/alt/meta), `code` is a stable keycode name, and `key` is
    the logical key name matching desktop conventions (letters/digits from keycode
    or character map; `backspace`, `delete`, `enter`, `escape`, `space`, `tab`,
    `arrowleft/right/up/down`, `home`, `end`; printable characters from
    `device_key_character_map` when available, including shifted symbols). Ignore
    pure modifier keys and `KeyAction::Multiple`.
  - Keydown dispatch mirrors desktop: app shortcuts via `ayas_native::shortcut::ShortcutMap`
    and `on_shortcut`; focus traversal/activation via `FocusManager::handle_key`
    (Tab moves focus, etc.); then `on_node_event(focused, event)` when a node is
    focused, else `on_event(event)`. Mark dirty and redraw. Log key events at debug
    or info sparingly: `android_key: key=<key> action=down` (avoid flooding).
  - On `InputEvent::TextEvent(state)`: store previous state; send to the focused
    node `Event::with_payload("ime", EventPayload::Input { value: state.text.clone() })`
    when the text changed; when `compose_region` is `Some(span)` send
    `Event::with_payload("composition", EventPayload::Composition { data: substring })`;
    when it becomes `None` after composing send
    `Event::with_payload("composition", EventPayload::Composition { data: String::new() })`
    to clear the preedit. Log `android_ime: text_len=N composing=bool selection=start..end`.
    When the app changes text from events, sync the IME via
    `app_handle.set_text_input_state(TextInputState { text, selection, compose_region })`
    using the app's field state. To avoid feedback loops: keep a `last_ime_text`
    and only call `set_text_input_state` when the app text differs from the last
    IME state; the cleanest host-neutral contract is a third defaulted hook
    `fn text_input_state(&self) -> Option<(String, (usize, usize), Option<(usize, usize)>)>`
    on `NativeApp` (text, caret start..end, optional composition span in char
    indices); the host pushes it to `set_text_input_state` when the focused app
    wants input and the tuple changed. Document whatever exact shape you choose and
    keep it platform neutral.
  - On `InputEvent::TextAction(action)`: send the focused node
    `Event::with_payload("imeaction", EventPayload::Input { value: format!("{action:?}") })`
    and log `android_ime: action=<Name>`; app decides what Done/Go/Send etc. mean.
  - When focus is lost or the focused node changes away from an input, clear
    pressing state and let the soft-input sync hide the keyboard.
- Put pure mapping helpers (keycode integer/name to logical key name, meta state to
  `Modifiers`, IME state diff to event list, soft input state machine) in
  host-testable functions in `touch.rs`/`ime.rs` with unit tests (host compiles
  them; redroid-only glue stays cfg-gated).

#### Acceptance Criteria

- [x] `NativeApp` gains the documented defaulted hooks (soft input, data dir, text
      input state) with no breakage in ayas-desktop or examples; workspace tests and
      clippy pass.
- [x] Host shows the soft keyboard with editor info when a text field is focused and
      hides it on blur; logs `android_lifecycle: soft_input=...`.
- [x] Hardware key events and IME text states/actions reach the focused node as
      `keydown`/`keyup`, `ime`, `composition`, `imeaction` events; shortcuts and Tab
      focus traversal still work; the app text is synced back to the IME.
- [x] Pure helpers have unit tests covering letters, digits, backspace, enter,
      arrows, tab, shift; IME diff cases (append, replace, compose start/update/clear);
      soft input state transitions.
- [x] Host and Android-target clippy clean; files <= 600 lines.

### S76-002: Smoke app text field with caret, selection and persisted state

| Field | Value |
| --- | --- |
| **Ticket ID** | S76-002 |
| **Title** | Single-line name field using `TextEdit`, focus request, decorations and `state.json` persistence |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Context

Mirror `examples/desktop-notes/src/app.rs` for a focused field: a node with a stable
id, the edit value rendered as its text, `field_decorations(edit, rect, size, weight,
(rect.x, rect.y))` appended in `decorations()` from the layout rect captured in
`on_layout`, and focus tracked through `on_focus`. The smoke app becomes a small
form: heading "Ayas Android", a white single-line field (id `name`, placeholder text
"Name" when empty, `TextEdit::new("")` with `single_line = true`), the counter
"Taps: N", the white "Tap me" button, and a hint line with the last IME action.

#### Acceptance Criteria

- [x] `SmokeApp` owns `name: TextEdit`, `focused_field: bool`, `taps: u32` and node
      ids mapped from the scene; `wants_soft_input()` returns `focused_field`;
      `on_focus` sets it from whether the focused node is the field and calls
      `connect`/`clear` composition as needed; `text_input_state()` returns the
      field's text, caret span and composition span for the host to push to the IME.
- [x] Tap on the field focuses it (host focus + `android_focus` log), soft input
      shows; tap on the button or outside moves focus away, soft input hides,
      composition is committed or cancelled consistently.
- [x] Events routed to the field: `keydown` goes through `TextEdit::handle_event`
      (printable keys, backspace, delete, arrows, home/end, space, ctrl+a; Enter
      ignored because `single_line`); `ime` replaces the value with the IME text and
      sets the caret from `selection.end` (add a small `TextEdit::set_caret(cursor:
      usize)` method with docs and tests if needed); `composition` updates or clears
      the preedit; `imeaction` Done/Go/Search/Send clears focus and marks dirty.
      Every change requests a redraw (host marks dirty on events it dispatches).
- [x] `decorations()` returns focus ring when focused plus `field_decorations` for
      the field; caret is visible after focus and moves with arrows/typing; selection
      shows after select-all (`keyevent` ctrl+a or `input keycombination` if adb
      supports it).
- [x] `on_data_dir` stores the app data dir; every state change writes
      `state.json` (hand-rolled JSON escaping, no new dependency) containing
      `{"name":"...","taps":N,"last_action":"..."}`; manifest sets
      `android:debuggable="true"` so `run-as` can read it.
- [x] Logs: `android_smoke: text_len=N`, `android_smoke: state name_len=N taps=N`,
      `android_smoke: ime_action=<Name>`; no panics on empty text, UTF-8 (try
      `input text` with ASCII and an accent via key events or adb clipboard if easy).
- [x] Host tests for new pure helpers and `TextEdit::set_caret`; workspace clippy and
      quick gate pass.

### S76-003: Redroid15 text-entry evidence

| Field | Value |
| --- | --- |
| **Ticket ID** | S76-003 |
| **Title** | Drive focus, soft keyboard, `input text`, key events, taps and persistence on redroid15 twice |
| **Priority** | P0 |
| **Type** | Test / Evidence |
| **Estimated Effort** | S |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] Fresh install and launch; screenshot `android-ime-before.png` (empty field,
      counter 0). Tap the field (record physical coordinates); logcat shows
      `android_focus` on the field and `android_lifecycle: soft_input=true`;
      `dumpsys input_method` is checked and its `mInputShown` / served view lines
      recorded (if the soft keyboard stays hidden, apply
      `settings put secure show_ime_with_hard_keyboard 1`, relaunch, and report both
      results honestly).
- [x] `adb shell input text "ayas"` produces `android_smoke: text_len=4` and
      `run-as dev.arcaned7.ayas.spike cat files/state.json` shows `"name":"ayas"`;
      screenshot `android-ime-after.png` shows the typed text and caret in the field.
- [x] `adb shell input keyevent KEYCODE_DPAD_LEFT` then `KEYCODE_DEL` deletes one
      character (state `"aya"` or the expected result of the sequence; report the
      exact sequence and result); a shifted/uppercase key (`KEYCODE_SHIFT_LEFT` with
      `KEYCODE_A` or `input text "Z"`) inserts the right character; `KEYCODE_ENTER`
      does nothing on the single-line field; `ctrl+a` via
      `input keycombination 113 29` (if supported) selects all and the screenshot
      shows the selection highlight.
- [x] Tapping the button increments taps while the field is no longer focused, the
      keyboard hides (`soft_input=false`, dumpsys confirms) and `state.json` shows
      both `name` and `taps` updated; tapping outside does not change state.
- [x] A second full run reproduces the same logs and state. Save full
      `logcat -d` dumps to `/opt/data/cache/scratch/android-ime-run1.log` and
      `android-ime-run2.log` and screenshots to the same directory; orchestrator
      copies them to `artifacts/m5/` and inspects them.
- [x] `cargo xtask ci --quick`, `cargo clippy --workspace --all-targets -- -D warnings`,
      Android-target clippy with `-D warnings` and `cargo deny check` pass (the
      orchestrator runs the full 12-gate before the commit).

## Completion notes

- Commit `e8ea411`, gate report `artifacts/m5/sprint-76.json` (12/12 PASS).
- NativeApp hooks: `wants_soft_input`, `on_data_dir`, `text_input_state` (with
  `TextImeState`); `TextEdit::set_caret`; `TextEdit` IME text, composition and
  action routing in the smoke app with caret and selection decorations aligned to
  the field padding (24 px text).
- Host: soft input sync with editor info (`TYPE_CLASS_TEXT`, `Done`), key event
  mapping (`android_key: key=...`), IME text/composition/action dispatch, shortcuts
  and focus traversal, state push to `set_text_input_state`, debuggable manifest.
- Shared fix: `hit_test` skipped every node with text, but `<input>`/`<textarea>`
  store their `value` as the node text; it now skips only tag-less text nodes, so
  fields are tappable (also fixes desktop-notes search). Regression test added.
- Redroid15 runs (twice): field tap (360, 200) -> `android_focus` on node 4,
  `soft_input=true`, dumpsys `mInputShown=true`; `input text "ayas"` ->
  `text_len=4`, state `ays` after DPAD_LEFT + DEL, `Z` inserted (state `ayZs`),
  ENTER ignored, ctrl+a highlight covers the glyphs; button tap (360, 420) ->
  `soft_input=false`, `click count=1`, state `{"name":"ayZs","taps":1}`;
  outside tap leaves state unchanged.
- Screenshots: `artifacts/m5/android-ime-before.png`, `android-ime-after.png`
  (text, caret at end, keyboard), `android-ime-select.png` (full selection);
  excerpts in `artifacts/m5/android-ime-run{1,2}-excerpt.log`.
- `tools/android/adb.sh install` now polls `pm path` and treats silent rc 0
  installs as success; two consecutive installs returned rc 0.

## Sprint commit message

```bash
git add -A
git commit -m "feat(android): text field, IME and key input on the native host (p0)

- S76-001: soft input sync, editor info, key and IME event routing with tests
- S76-002: smoke app name field with TextEdit, caret/selection decorations and state.json
- S76-003: redroid15 text entry, key events, persistence and screenshots"
```
