# Sprint 78: P0 Android demo and evidence

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Android demo and evidence |
| **Sprint Goal** | Ship a real `examples/android-demo` native `rsx!` app (text field, Add button, togglable list, JSON state) as its own APK with a generalized packaging/adb toolchain, add `tools/android/redroid-smoke.sh` that drives the demo end to end and verifies the saved JSON twice, and capture the artifacts and README Android section |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature / Evidence |
| **Primary Owner** | Hermes orchestrator (writer subagent batch) |
| **Source** | `sprint-planning/PLAN-M5.md` sprint 78; PRD section 12 M5 exit criterion (demo apk with native UI) |
| **Depends On** | Sprints 75-77 |
| **Status** | ✅ Complete, commit b8a4a01 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

- `cargo xtask ci --report artifacts/m5/sprint-78.json` (twelve gates)
- `cargo clippy -p android-demo --target aarch64-linux-android -- -D warnings`
- `cargo build -p android-demo --target aarch64-linux-android` (env: `ANDROID_NDK_HOME=/opt/data/android/android-ndk-r27c`, `CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$PWD/tools/android/ndk-linker.sh`)
- `ANDROID_MANIFEST=examples/android-demo/android/AndroidManifest.xml ANDROID_LIB=target/aarch64-linux-android/debug/libandroid_demo.so ANDROID_LIB_NAME=android_demo tools/android/build-apk.sh /opt/data/cache/scratch/android-demo.apk`
- `tools/android/redroid-smoke.sh /opt/data/cache/scratch/android-demo.apk`

## Sprint Goal Statement

The smoke feature proved each Android capability in isolation; the M5 exit
criterion is a demo APK with a native UI built with `rsx!`. This sprint turns the
smoke into a small product-shaped app in `examples/android-demo`: a text field with
the shared `TextEdit` (IME, hardware keys, caret and selection decorations), an Add
button that appends items to a list, tappable list rows that toggle done, and
`state.json` persistence through serde_json. The packaging and ADB helpers become
generic enough for any package and library name, and a reproducible redroid smoke
script drives the whole flow, checks the saved JSON after every step, runs twice and
records the screenshots and logs that M5 evidence needs.

## Environment context (verified 2027-01-01)

- Repo `/opt/data/workspace/ayas`, branch `main` at `478cff2`. Read
  `sprint-planning/PLAN-M5.md`, this file, `docs/dev-charter.md`,
  `crates/ayas-android/src/{lib.rs,host.rs,smoke.rs,platform.rs,a11y.rs}`,
  `examples/desktop-notes/{Cargo.toml,src/app.rs}` (rsx!, ids, decorations, event
  routing) and `tools/android/{build-apk.sh,adb.sh,README.md}`.
- Workspace members are `crates/*`, `examples/*`, `xtask`; a new
  `examples/android-demo` joins automatically. `desktop-notes` uses `ayas` (facade,
  `ayas::prelude::*`, `rsx!`), `ayas-core`, `ayas-scene`, `ayas-style`,
  `serde`/`serde_json` (already in Cargo.lock and deny.toml allowlist).
- Android host API (ayas-android): `set_android_app(app)`, `AndroidOptions { theme }`,
  `run_with_options(app, options)`, trait `AndroidPlatformApp: NativeApp {
  fn on_platform(&mut self, AndroidPlatform) {} }`, `NativeApp` hooks
  (`wants_soft_input`, `text_input_state`, `on_data_dir`, `on_back`,
  `on_node_event`, `on_focus`, `on_layout`, `on_scene`, `decorations`). The Android
  `android_main` entry must be `#[unsafe(no_mangle)] pub extern "C" fn android_main(app:
  android_activity::AndroidApp)` in the demo crate with `android_logger::init_once`
  (tag `ayas`) and `ayas_android::set_android_app(app)` before `run_with_options`.
  Crate needs `[lib] crate-type = ["cdylib", "rlib"]` so the host gate can build and
  test it on Linux with cfg-gated Android code; android-activity/android_logger/log
  live under `[target.'cfg(target_os = "android")'.dependencies]`.
- Tools: `tools/android/build-apk.sh` currently hardcodes the smoke manifest, the
  `libayas_android.so` path and copies it to `lib/arm64-v8a/libmain.so`; the bridge
  packages through the `android-build` container (aapt2/zip/zipalign) and signs on
  the host with `/opt/data/android/jre/bin/java` + `/opt/data/android/sdk-tools/apksigner.jar`
  (stable keystore `/opt/data/android/sdk-tools/debug.keystore`). `adb.sh` package
  defaults to `dev.arcaned7.ayas.spike` via `ANDROID_PACKAGE` (launch hardcodes the
  spike package and `android.app.NativeActivity`). Redroid15 is 720x1280 @ 320 dpi
  (logical 360x640); `uiautomator dump` works and exposes texts/content-desc;
  `run-as <package> cat files/state.json` works with `android:debuggable="true"`.
  LatinIME soft keyboard, back key, clipboard, Toast, Vibrator, ACTION_VIEW to
  `org.chromium.webview_shell` and AccessKit (15 nodes) all work from sprint 77.

## Tickets

### S78-001: `examples/android-demo` native rsx! app

| Field | Value |
| --- | --- |
| **Ticket ID** | S78-001 |
| **Title** | Demo crate with field, Add, togglable item list, JSON state and its own manifest |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | L |
| **Status** | 🔄 Planned |

#### Design

- `examples/android-demo/Cargo.toml`: package `android-demo`, `publish = false`,
  workspace lints, `[lib] crate-type = ["cdylib", "rlib"]`, deps `ayas`, `ayas-core`,
  `ayas-native`, `ayas-android`, `ayas-scene`, `ayas-style`, `serde` (derive),
  `serde_json`; Android-only deps `android-activity 0.6.2` (native-activity feature),
  `android_logger 0.15`, `log`. Add `examples/android-demo/android/AndroidManifest.xml`
  with package `dev.arcaned7.ayas.demo`, label "Ayas Demo",
  `android:debuggable="true"`, `android:hasCode="false"`, NativeActivity exported
  with `android.app.lib_name="android_demo"`.
- App model (`src/model.rs`): `Item { text: String, done: bool }`, `DemoState {
  items: Vec<Item>, adds: u32 }` with serde derive; `load(dir)`/`save(dir)` via
  `state.json` (atomic-ish write through a temp file plus rename or direct write)
  with error logging; pure tests for load/save round trip, JSON escaping, and
  toggle/add rules on the host.
- App (`src/app.rs`): `DemoApp` implementing `ayas_native::NativeApp` and
  `AndroidPlatformApp`; `render()` builds the UI with `rsx!` from `ayas::prelude`:
  blue `bg-primary` main column, heading "Ayas Demo" (`text-3xl`), white single-line
  field id `item` with `aria-label="New item"` (placeholder text "New item" when
  empty, rendered text from `TextEdit::value()`), a row with "Add" button id `add`
  and a count label ("Items: N"), then the list: one button per item with id
  `item-<index>`, class alternating/bordered white card, showing `"[x] " + text`
  when done else the text; tapping toggles done. Field tapping focuses it; typing
  goes through `TextEdit::handle_event` for keydown and the `ime`/`composition`/
  `imeaction` events (reuse the smoke patterns); `field_decorations` with the
  padded content rect and matching font size (24 px for `text-2xl`);
  `wants_soft_input` = field focused; `text_input_state` from the edit; `on_back`
  clears focus (handled) or returns false; `on_data_dir` loads state then logs
  `android_demo: loaded items=N adds=M`; every change persists and logs
  `android_demo: added item="..." count=N`, `android_demo: toggled item=<i> done=bool`,
  `android_demo: state items=N adds=M`. Add ignores empty/whitespace text. Keep each
  file under 600 lines and document public items.
- Entry (`src/lib.rs` or `src/main.rs`-style lib module): `android_main(app)` with
  android_logger init, `ayas_android::set_android_app(app)`, theme with
  `--color-primary` `#236b9a`, `run_with_options(DemoApp::default(), ...)`, error log
  `android_demo: host_error=...`; host build compiles with the entry cfg-gated out.
- Root workspace test/clippy must pass on Linux (model tests, formatting).

#### Acceptance Criteria

- [x] Crate builds for host and for `aarch64-linux-android` (cdylib
      `libandroid_demo.so`), Android-target clippy `-D warnings` and workspace clippy
      clean; files <= 600 lines.
- [x] UI has the field (id `item`), Add button (id `add`), item rows (id
      `item-<index>`) via `rsx!`; state.json round-trips through serde_json; Add
      ignores empty text; toggle flips done; persistence reloads on start.
- [x] Pure model/state tests pass on host; `state.json` has
      `{"items":[{"text":"...","done":false}],"adds":1}` shape.

### S78-002: Generic packaging, adb and `redroid-smoke.sh`

| Field | Value |
| --- | --- |
| **Ticket ID** | S78-002 |
| **Title** | Parameterized build-apk/adb helpers and a repeatable redroid smoke script for the demo |
| **Priority** | P0 |
| **Type** | DevOps / Test |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Design

- `tools/android/build-apk.sh`: accept env/args for manifest (`ANDROID_MANIFEST`,
  default `crates/ayas-android/android/AndroidManifest.xml`), library path
  (`ANDROID_LIB`, default the smoke `libayas_android.so`) and library name
  (`ANDROID_LIB_NAME`, default `main`); copy to `lib/arm64-v8a/lib<name>.so`; keep
  the container bridge (aapt2/zip/zipalign) and native host signing; keep the old
  defaults working for the smoke APK; update `tools/android/README.md` with the demo
  invocation and the NDK/JRE/SDK env vars.
- `tools/android/adb.sh`: make `launch` use `${ANDROID_PACKAGE:-dev.arcaned7.ayas.spike}`
  and `${ANDROID_ACTIVITY:-android.app.NativeActivity}`; uninstall/install use
  `ANDROID_PACKAGE`; add `run-as`/`input` pass-through if useful.
- `tools/android/redroid-smoke.sh` (executable, bash, no em dashes, header usage):
  args: `APK` (default `/opt/data/cache/scratch/android-demo.apk`), `--out DIR`
  (default `/opt/data/cache/scratch`), package `ANDROID_PACKAGE` default
  `dev.arcaned7.ayas.demo`, activity `android.app.NativeActivity`. Steps:
  install; clear logcat; launch; wait for `android_a11y: nodes=` or
  `android_demo: loaded` (poll logcat up to 15 s); screenshot `android-demo-start.png`;
  tap the field by resolving its bounds from `uiautomator dump` (pull XML, parse with
  `python3` the node whose text or content-desc matches the field, take centre) or
  documented coordinates if parsing is brittle; `input text Milk`; tap Add (resolve
  by text "Add" bounds); read `run-as $PACKAGE cat files/state.json`, assert JSON
  `items[0].text == "Milk"` and `adds == 1`; add a second item `Bread` similarly and
  assert two items; tap the first item row (resolve by text "Milk") and assert
  `items[0].done == true` and screenshot `android-demo-done.png`; press BACK to
  dismiss the keyboard (assert `android_back: handled` + `soft_input=false`), then
  BACK again to finish; relaunch and assert `android_demo: loaded items=2 adds=2`
  (persisted state restored); save a filtered ayas logcat excerpt to
  `$OUT/android-demo-run1.log`; repeat the whole flow a second time writing
  `android-demo-run2.log` and compare the JSON asserts pass twice. Use `python3 -c`
  json parsing for assertions (no jq dependency assumed; if jq exists fine);
  fail fast with clear messages and non-zero exit; never edit repo files; temp files
  under `/opt/data/cache/scratch` or /tmp.
- Run the script twice end to end with `/opt/data/cache/scratch/android-demo.apk`,
  saving `artifacts`-ready outputs `android-demo-start.png`, `android-demo-done.png`,
  `android-demo-run1.log`, `android-demo-run2.log` in `/opt/data/cache/scratch/`
  (orchestrator copies them into `artifacts/m5/`).

#### Acceptance Criteria

- [x] `build-apk.sh` builds the demo APK with manifest/lib/lib name overrides and
      still builds the smoke APK with defaults; `bash -n` clean for all scripts.
- [x] `adb.sh launch` respects `ANDROID_PACKAGE`/`ANDROID_ACTIVITY`.
- [x] `redroid-smoke.sh` runs the full flow twice, asserting state.json after each
      action (Milk added, Bread added, first item toggled done, relaunch loaded two
      items), captures both screenshots and both logs, and exits 0; report the exact
      assertions and outputs.
- [x] Logs contain `android_demo:` add/toggle/load lines, `android_back: handled`,
      `android_lifecycle: soft_input=false` and the a11y node count.

### S78-003: README Android section and evidence bundle

| Field | Value |
| --- | --- |
| **Ticket ID** | S78-003 |
| **Title** | README Android usage/limits (orchestrator), artifacts copied to artifacts/m5 and checked |
| **Priority** | P0 |
| **Type** | Docs / Evidence |
| **Estimated Effort** | S |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] Orchestrator writes the README Android section (build prerequisites, tools
      scripts, demo APK, redroid smoke, capabilities, limits: verification on redroid
      software Vulkan, hosted CI builds APK only, no emulator runtime in CI) and
      copies `android-demo-start.png`, `android-demo-done.png`,
      `android-demo-run{1,2}.log` and the sprint gate report into `artifacts/m5/`;
      screenshots visually inspected (demo UI list with Milk/Bread and the toggled
      done state).
- [x] `cargo xtask ci --report artifacts/m5/sprint-78.json` passes 12/12; sprint
      commit + docs commit with hash pushed to `main`.

## Completion notes

- Commit `b8a4a01`, gate report `artifacts/m5/sprint-78.json` (12/12 PASS).
- `examples/android-demo` (app.rs, model.rs, lib.rs; 387 lines total) with `rsx!`
  UI: field id `item` (TextEdit, placeholder/aria-label "New item", caret and
  selection decorations), Add button id `add` (ignores empty text), counter
  "Items: N", item rows id `item-<i>` toggling done ("[x] " prefix), serde_json
  `state.json` load/save, host model tests; manifest package
  `dev.arcaned7.ayas.demo`, lib name `android_demo`.
- Tools: `build-apk.sh` takes `ANDROID_MANIFEST`, `ANDROID_LIB`,
  `ANDROID_LIB_NAME` (defaults keep the smoke APK); `adb.sh launch` uses
  `ANDROID_PACKAGE`/`ANDROID_ACTIVITY`; new `redroid-smoke.sh` installs, launches,
  resolves tap targets from `uiautomator dump`, types Milk and Bread, asserts
  `state.json` after each step with python3, toggles Milk done, checks back handling
  and relaunch load, runs twice and writes screenshots/logs.
- Demo APK: 52,187,584 bytes, signed on host; smoke APK with defaults 51,270,072
  bytes.
- Redroid15 runs (twice): taps field (180,176), Add (92,317), Milk (360,453);
  assertions passed for adds=1 Milk, adds=2 Bread, Milk done=true, back handled +
  soft_input=false, back system, relaunch `android_demo: loaded items=2 adds=2`;
  logs show `android_demo: added item="Milk" count=1`, `added item="Bread" count=2`,
  `toggled item=0 done=true`, `android_a11y: nodes=10/14`.
- Screenshots `artifacts/m5/android-demo-start.png` (title, field, Add, Items: 0) and
  `android-demo-done.png` ([x] Milk, Bread unchecked, Items: 2) visually verified;
  logs `artifacts/m5/android-demo-run{1,2}.log`.
- README Android section and docs links added; PLAN-M5 updated.

## Sprint commit message

```bash
git add -A
git commit -m "feat(android): rsx demo app with list, state and redroid smoke script (p0)

- S78-001: examples/android-demo with TextEdit field, Add, togglable list and JSON state
- S78-002: parameterized APK/adb helpers and redroid-smoke.sh with state assertions
- S78-003: README Android section and demo evidence artifacts"
```
