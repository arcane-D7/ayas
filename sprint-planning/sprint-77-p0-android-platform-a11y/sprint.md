# Sprint 77: P0 Android platform services and accessibility

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Android platform services and a11y |
| **Sprint Goal** | Give the Android host the platform contract and system services through JNI (safe area from window insets, back handling, clipboard, Toast notifications, ACTION_VIEW open_url, haptics, runtime permission helpers) and publish the scene accessibility tree with accesskit_android so uiautomator sees the UI, proven on redroid15 |
| **Duration Estimate** | ~2 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (writer subagent batch) |
| **Source** | `sprint-planning/PLAN-M5.md` sprint 77; PRD section 7.9 FR-P3 |
| **Depends On** | Sprint 76 |
| **Status** | ✅ Complete, commit e237086 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

- `cargo xtask ci --report artifacts/m5/sprint-77.json` (twelve gates)
- `cargo clippy -p ayas-android --target aarch64-linux-android -- -D warnings`
- `ANDROID_NDK_HOME=/opt/data/android/android-ndk-r27c CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$PWD/tools/android/ndk-linker.sh cargo build -p ayas-android --features smoke --target aarch64-linux-android`
- `tools/android/build-apk.sh /opt/data/cache/scratch/ayas-android-debug.apk`
- `tools/android/adb.sh install|launch|clear|logcat|screencap` plus `adb shell uiautomator dump`, `adb shell input keyevent KEYCODE_BACK`

## Sprint Goal Statement

Sprints 75 and 76 gave the Android host rendering, touch, focus and text input.
FR-P3 also lists native platform services and accessibility. The desktop adapter
implements `ayas_platform::Platform` (safe area, theme, clipboard, notify, open_url)
and publishes an AccessKit tree; Android must reach parity with its own APIs and add
the mobile-specific back, haptic and permission helpers. All of it goes through the
Activity handle that `android-activity` exposes (`vm_as_ptr`, `activity_as_ptr`) with
the `jni 0.22` crate, and accessibility uses `accesskit_android 0.10.0` (matching
`accesskit 0.25.2`) with its `embedded-dex` feature so no Java/Gradle build is
needed. The sprint closes with a Services button in the smoke app, a uiautomator dump
containing the app labels, and back-key handling proven on redroid15.

## Environment context (verified 2027-01-01)

- Repo `/opt/data/workspace/ayas`, branch `main` at `e1e74b9`. Read
  `sprint-planning/PLAN-M5.md`, this file, `docs/dev-charter.md`,
  `crates/ayas-platform/src/lib.rs`, `crates/ayas-desktop/src/{platform.rs,host.rs}`,
  `crates/ayas-native/src/{lib.rs,accessibility.rs,focus.rs}`,
  `crates/ayas-android/src/{host.rs,smoke.rs,ime.rs,touch.rs,lib.rs}` and
  `examples/desktop-notes/src/app.rs`.
- `android-activity 0.6.2`: `AndroidApp::{vm_as_ptr() -> *mut c_void,
  activity_as_ptr() -> *mut c_void, config(), content_rect(), sdk_version(),
  run_on_java_main_thread(Box<dyn FnOnce()>) -> bool?, internal_data_path()}`.
  `app.window_insets()` returns `None` on the NativeActivity backend (game-activity
  only): read insets through JNI instead: activity -> getWindow() -> getDecorView()
  -> getRootWindowInsets() -> getInsets(WindowInsets.Type.systemBars()) or the
  deprecated getSystemWindowInset* getters; content rect from `app.content_rect()`
  is a second source to cross-check. `ConfigurationRef` exposes density; check
  whether it exposes night mode (`ui_mode`/`night`) for `Platform::theme`.
- `jni 0.22.5` is already an Android dependency of ayas-android. Unsafe blocks are
  allowed in this crate with SAFETY comments (local `#[allow(unsafe_code)]`).
  JNI classes/methods needed: `android.content.ClipboardManager`
  (`getSystemService("clipboard")`, `setPrimaryClip(ClipData.newPlainText(...))`,
  `getPrimaryClip()`, `getItemAt(0).getText()`), `android.widget.Toast.makeText(ctx,
  text, LENGTH_SHORT).show()` (UI thread / Looper), `android.content.Intent`
  (`ACTION_VIEW`, `Uri.parse(url)`, `startActivity`), `android.os.Vibrator`
  (`getSystemService("vibrator")`, `vibrate(VibrationEffect.createOneShot(ms,
  DEFAULT_AMPLITUDE))`, manifest `<uses-permission android:name="android.permission.VIBRATE"/>`),
  `Activity.checkSelfPermission(String)`, `Activity.requestPermissions(String[], int)`.
  `run_on_java_main_thread` posts a closure to the Java main thread; use
  `JavaVM::from_raw(app.vm_as_ptr() as *mut sys::JavaVM)` and `attach_current_thread`
  or `get_env` inside it for Toast / startActivity if direct calls from the native
  thread misbehave. Keep the JavaVM and a global ref to the Activity alive for the
  platform handle; `AndroidPlatform` should be `Send + Sync` like `DesktopPlatform`.
- `accesskit_android 0.10.0` (crates.io, MIT OR Apache-2.0; depends on accesskit
  0.25.2, accesskit_consumer 0.39.3, jni 0.22.4, log): `InjectingAdapter::new(&mut Env,
  &JObject host_view, activation_handler, action_handler)` installs a Java
  `AccessibilityDelegate`/`AccessibilityNodeProvider` on `host_view`; then
  `update_if_active(|| tree_update)` pushes a full `accesskit::TreeUpdate`. With
  feature `embedded-dex` it loads its bundled `classes.dex` through
  `InMemoryDexClassLoader` and registers the native methods, so the APK needs no
  classes.dex (works with `android:hasCode="false"`). The host view must not already
  have an accessibility delegate: try `activity.getWindow().getDecorView()
  .findViewById(0x01020002)` (`android.R.id.content`, the content FrameLayout); if
  the delegate installation fails, inspect what view is available and report. Use
  `ayas_native::accessibility::build_tree_update(&a11y, scale, focused)` (same
  builder as desktop) to produce the update; keep it in an `Arc<Mutex<...>>` shared
  with the activation handler (return the latest clone; build one before creating the
  adapter if possible) and route `ActionRequest`s (Focus, Click, SetValue, Blur) into
  a queue consumed by the host loop, applying them like desktop
  `accessibility_action` (focus manager, `on_focus`, synthetic click via
  `on_node_event`, `on_node_value`). Log `android_a11y: nodes=N` on first publish and
  `android_a11y: action=<Action>` for routed requests.
- redroid15: has `/system/bin/uiautomator`; `pm query-activities -a
  android.intent.action.VIEW -d https://example.com` resolves to
  `org.chromium.webview_shell.WebViewBrowserActivity`, so open_url can really start
  an activity. Display 720x1280 @ 320 dpi; status bar insets are 48 px tall
  (`InsetsSource type=statusBars frame=[0,0][720,48]`), navigation bar similar at the
  bottom; there is no display cutout. Swipe-forward predictive back is not opted
  in; KEYCODE_BACK arrives as a key event and the default activity behaviour finishes
  the activity if not consumed.
- Smoke app current state (sprint 76, commit e8ea411): heading "Ayas Android", input
  id `name` (single line, phone field at (360, 200) physical), "Taps: N", button id
  `tap` "Tap me" (~(360, 420)), "IME: <last action>" line; `state.json` persisted
  through `on_data_dir`. Running the app on redroid takes ~1 s after
  `tools/android/adb.sh launch`; `adb.sh install` now polls `pm path`.

## Tickets

### S77-001: `AndroidPlatform` services and back handling

| Field | Value |
| --- | --- |
| **Ticket ID** | S77-001 |
| **Title** | Platform trait implementation over JNI, safe area, back hook, haptics and permissions with host-testable helpers |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | L |
| **Status** | 🔄 Planned |

#### Design

- New `crates/ayas-android/src/platform.rs` (plus pure helpers, e.g. in `touch.rs` or
  `platform/math.rs`, so the host tests cover them):
  - `AndroidPlatform` holding a `JavaVM` (from `app.vm_as_ptr()`), a global ref to
    the Activity (`app.activity_as_ptr()`), the density scale and the last safe
    area; implements `ayas_platform::Platform`: name `"android"`, capabilities
    `{ touch: true, virtual_keyboard: true, ime: true, a11y: true, back_gesture: true,
    notifications: true, .. }`, `safe_area()` (logical px, refreshed on
    InsetsChanged/ConfigChanged), `theme()` from night mode if available else Light,
    `clipboard_get`/`clipboard_set` (ClipData), `notify` (Toast on the UI thread),
    `open_url` (validate http/https/mailto, then ACTION_VIEW startActivity),
    `raw_handle` (the JNI handles struct).
  - Inherent `AndroidPlatform` helpers: `vibrate(ms)` (VibrationEffect, manifest
    VIBRATE permission), `has_permission(name) -> bool` and
    `request_permission(name, request_code) -> bool` wrappers around
    `checkSelfPermission`/`requestPermissions`. Log each service call:
    `android_platform: clipboard_set len=N`, `clipboard_get len=N`, `notify`,
    `open_url url=..`, `vibrate ms=..`, `permission name=.. granted=bool`,
    `safe_area top=.. right=.. bottom=.. left=..`.
  - Safe area computation: read window insets from the decor view (systemBars or
    deprecated system-window insets), combine with `app.content_rect()` and the
    density scale into logical pixels (`SafeArea`). Test the pure conversion
    (physical insets + content rect + scale -> logical `SafeArea`, clamping
    negatives) on the host. On redroid expect top = 24 logical px (48 physical) and
    a bottom inset for the navigation bar; log the values and compare with dumpsys.
  - Back key: add a defaulted `fn on_back(&mut self) -> bool { false }` to
    `ayas_native::NativeApp` (returns true when the app consumed the back action).
    The host maps Keycode::Back Down to `app.on_back()`; on true log
    `android_back: handled`, hide soft input if needed, clear focus and mark dirty;
    on false log `android_back: system` and let the event be unhandled (return
    `InputStatus::Unhandled` from the input iterator callback for that event so the
    activity finishes). Escape may also map to `on_back` if consistent with desktop.
  - Platform hook: add `AndroidPlatformApp` in ayas-android
    (`fn on_platform(&mut self, _platform: AndroidPlatform) {}`) mirroring
    `DesktopPlatformApp`, and require `A: NativeApp + AndroidPlatformApp` in
    `run`/`run_with_options`; call it once after surface init with the platform
    handle and refresh safe area on InsetsChanged/ConfigChanged. Implement the trait
    for SmokeApp. Keep all Android glue cfg-gated so host tests compile.
- Manifest: add VIBRATE permission; keep debuggable.

#### Acceptance Criteria

- [x] `AndroidPlatform` implements `Platform` and the extra helpers, is `Send + Sync`,
      and is delivered to the app through `AndroidPlatformApp::on_platform`.
- [x] Safe area is computed from window insets + content rect + density with pure
      host tests; host logs `android_platform: safe_area ...` and refreshes on
      insets/config changes.
- [x] Back key calls `NativeApp::on_back`; handled path logs `android_back: handled`
      and hides the keyboard, unhandled path logs `android_back: system` and lets the
      activity finish (no crash).
- [x] Clipboard, Toast, open_url, vibrate and permission helpers implemented via JNI
      with validation tests for URL schemes on the host; clippy for host and Android
      target clean; files <= 600 lines.

### S77-002: AccessKit Android adapter and smoke app services

| Field | Value |
| --- | --- |
| **Ticket ID** | S77-002 |
| **Title** | Publish the scene a11y tree through accesskit_android and add Services/Open/back flows to the smoke app |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | L |
| **Status** | 🔄 Planned |

#### Design

- New `crates/ayas-android/src/a11y.rs` (cfg target_os android; shared state types
  testable on host where possible): create the `InjectingAdapter` on the content
  view after the first scene/a11y tree exists; store `Arc<Mutex<A11yShared>>` with
  the latest `TreeUpdate` and a pending action queue. Activation handler returns the
  latest tree clone (If `None`, return None and the adapter asks again; ensure the
  host builds the first tree before creating the adapter or immediately after and
  calls update_if_active). Action handler pushes `ActionRequest` into the queue.
  After each redraw (or when the a11y tree changes) call
  `update_if_active(|| latest_tree_update.clone())`; consume queued actions in the
  poll loop (focus, click/activate, set value, blur) with the same effects as
  desktop `accessibility_action` and log `android_a11y: action=...`. Log
  `android_a11y: nodes=N` once when the tree is first published.
- Add `accesskit_android = { version = "0.10.0", features = ["embedded-dex"] }` under
  the Android target dependencies; Cargo.lock updated; `cargo deny check` stays
  green (MIT/Apache-2.0).
- SmokeApp: implement `AndroidPlatformApp` (store `Option<AndroidPlatform>`), and
  extend the UI with two buttons beside/under "Tap me": "Services" (id `services`)
  and "Open" (id `open`) using a flex row so coordinates stay predictable; state
  JSON gains `services: N` and `last_action`. Services click runs, logging each
  result:
  - clipboard_set("ayas clipboard") then clipboard_get() == "ayas clipboard" ->
    `android_smoke: service clipboard=ok` (or `error=...`),
  - vibrate(30) -> `android_smoke: service vibrate=ok`,
  - notify("Ayas", "Hello from Android") -> `android_smoke: service notify=ok`,
  - has_permission("android.permission.VIBRATE") true and
    has_permission("android.permission.CAMERA") false ->
    `android_smoke: service permissions vibrate=true camera=false`,
  - safe_area log/values reflected in state.json (`safe_area` object) if useful.
  Open click calls open_url("https://example.com") and logs
  `android_smoke: service open_url=ok|error=...`.
  Back (`on_back`): if the name field is focused or composition active, clear focus
  (keyboard hides) and return true; otherwise return false. Log
  `android_smoke: back handled_target=field` when consumed. Ensure tests/uiautomator
  can find labels: node names from text ("Ayas Android", "Tap me", "Services",
  "Open") and the field's accessible name from `aria-label` or `placeholder="Name"`.

#### Acceptance Criteria

- [x] `accesskit_android` wired with `embedded-dex`; the adapter installs on the
      content view and publishes `build_tree_update` after redraws; a11y actions are
      routed back into focus/click/value handling without deadlocks.
- [x] Services and Open buttons work in the smoke app and log the expected lines;
      state.json reflects `services` and the field/taps as before.
- [x] `on_back` consumes back while the field is focused (hides keyboard) and
      returns false otherwise.
- [x] Host tests for pure helpers (action queue conversion, URL validation, safe
      area math); workspace and Android-target clippy clean; files <= 600 lines.

### S77-003: Redroid15 services, back and uiautomator evidence

| Field | Value |
| --- | --- |
| **Ticket ID** | S77-003 |
| **Title** | Prove services, safe area, open_url, a11y dump and back handling on redroid15 twice |
| **Priority** | P0 |
| **Type** | Test / Evidence |
| **Estimated Effort** | S |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] Fresh install and launch; logcat shows `android_platform: safe_area top=24 ...
      bottom=..` matching `dumpsys window displays` insets (record both); the
      adapter logs `android_a11y: nodes=N` (or reports the exact failure if the
      content view refuses the delegate).
- [x] `adb shell uiautomator dump /sdcard/ui.xml` + pull to
      `/opt/data/cache/scratch/android-a11y.xml` contains the labels "Ayas Android",
      "Tap me", "Services", "Open" and the field's name; report the matching nodes.
- [x] Tap "Services" (record coordinates): logcat shows clipboard round-trip ok,
      vibrate ok, notify ok, permissions vibrate=true camera=false; a screenshot
      captures the UI (and Toast if timing allows); tap "Open": browser activity
      starts (`dumpsys activity activities | grep mResumedActivity` or logcat
      `android_smoke: service open_url=ok`), the browser shows and pressing BACK /
      relaunching returns to the app (lifecycle pause/resume logged) without crash.
- [x] With the name field focused and keyboard visible (`mInputShown=true`),
      `input keyevent KEYCODE_BACK` hides the keyboard and logs
      `android_back: handled` while the activity stays resumed; a second BACK logs
      `android_back: system` and the activity leaves the foreground (task paused or
      finished, no crash). Relaunch returns to the app.
- [x] Two complete runs reproduce the same lines; save full logcat dumps to
      `/opt/data/cache/scratch/android-platform-run1.log` and `android-platform-run2.log`,
      screenshot `/opt/data/cache/scratch/android-platform.png`, and the a11y dump;
      the orchestrator copies them into `artifacts/m5/` and inspects the screenshots.
- [x] `cargo xtask ci --quick`, workspace clippy, Android-target clippy and `cargo
      deny check` pass (the orchestrator runs the full 12-gate before the commit).

## Completion notes

- Commit `e237086`, gate report `artifacts/m5/sprint-77.json` (12/12 PASS).
- `AndroidPlatform` (platform.rs, platform_insets.rs) over `jni 0.21`: `Platform`
  trait (name android, capabilities, safe area, theme, clipboard, Toast notify,
  open_url, raw_handle) plus vibrate, has_permission/request_permission; Toast and
  startActivity run on the Java main thread through `run_on_java_main_thread`.
  `AndroidPlatformApp::on_platform` delivers the handle; safe area refreshes on
  InsetsChanged/ConfigChanged. `NativeApp::on_back` drives back handling
  (`InputStatus::Unhandled` when not consumed).
- Accessibility (a11y.rs) uses `accesskit_android 0.10.0` with `embedded-dex`
  (its own jni 0.22) and `InjectingAdapter` on the content view; publishes
  `build_tree_update` (15 nodes) and drains a11y actions into focus/click/value
  handling. `uiautomator dump` exposes Ayas Android, Name, Tap me, Services, Open.
- Smoke app adds Services and Open buttons: clipboard round-trip (14 chars ok),
  vibrate(30), Toast notify, permissions VIBRATE=true CAMERA=false, open_url
  https://example.com launched org.chromium.webview_shell (pause/resume logged);
  state.json carries services=1 after the click (the smoke counter itself starts
  from zero on relaunch; persistence restore is out of scope).
- Redroid15 runs (twice): `safe_area top=24 right=0 bottom=48 left=0` (matches
  48 px status bar and 96 px navigation bar at 320 dpi); BACK with the field
  focused logged `android_back: handled`, hid the keyboard and stayed resumed;
  the next BACK logged `android_back: system`, finished the activity and relaunch
  worked. Evidence: `artifacts/m5/android-platform.png`, `android-a11y.xml`,
  `android-platform-run{1,2}-excerpt.log`.
- Cargo.lock: `accesskit_android 0.10.0` (accesskit_consumer 0.39.3) added and
  `zbus` raised to 5.19.3 for `cargo deny check`.

## Sprint commit message

```bash
git add -A
git commit -m "feat(android): platform services, back handling and AccessKit tree (p0)

- S77-001: AndroidPlatform over JNI, safe area, vibrate, permissions and back hook
- S77-002: accesskit_android adapter and smoke app Services/Open/back flows
- S77-003: redroid15 services, open_url, uiautomator dump and back evidence"
```
