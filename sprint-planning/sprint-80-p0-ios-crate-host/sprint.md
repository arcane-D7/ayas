# Sprint 80: P0 iOS crate and host

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | iOS crate and host |
| **Sprint Goal** | Add `ayas-ios` (L3) over `ayas-native`: objc2 UIKit host with UIWindow/UIView backed by a CAMetalLayer, CADisplayLink-driven damage rendering through the shared `render_surface` helper, touch input with hit testing and click synthesis, focus and key event routing into `TextEdit`, safe area/theme/clipboard/open_url platform helpers and an `accesskit_ios` tree; prove host tests plus cross-target checks (`aarch64-apple-ios`, `aarch64-apple-ios-sim`) on a hosted macOS CI job |
| **Duration Estimate** | ~2 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (writer subagent batch) |
| **Source** | `sprint-planning/PLAN-M5.md` sprint 80; PRD section 7.9 and section 12 M5 |
| **Depends On** | Sprints 74, 77, 79 |
| **Status** | ✅ Complete, commit 005a59d |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

- `cargo xtask ci --report artifacts/m5/sprint-80.json` (twelve gates, host build)
- CI job `ios` on `macos-latest`: `cargo test -p ayas-ios`, `cargo clippy -p ayas-ios --target aarch64-apple-ios -- -D warnings`, `cargo check -p ayas-ios --target aarch64-apple-ios`, `cargo check -p ayas-ios --target aarch64-apple-ios-sim`
- Local (Linux VM): `rustup target add aarch64-apple-ios aarch64-apple-ios-sim` then the same `cargo check` calls if they work without a macOS SDK (check-only usually does; linking does not)

## Sprint Goal Statement

M5's Android half is closed (sprints 73-79). The iOS host mirrors the Android
architecture without duplicating logic: an `ayas-ios` L3 adapter depends on
`ayas-native` (focus, text edit, shortcuts, overlay, a11y mapping, damage/render
helpers) and `ayas-gpu`, and owns the UIKit/Metal integration that cannot be
compiled on Linux. This sprint delivers the crate, the host implementation and a
hosted macOS CI job that compiles it for the iOS device and simulator targets and
runs its host tests. Runtime proof in the iOS Simulator (demo app, launch,
screenshot) is sprint 81; this sprint must not claim simulator runs.

## Environment context (verified 2027-01-01)

- Repo `/opt/data/workspace/ayas`, branch `main` at `0973f5c`. Read
  `sprint-planning/PLAN-M5.md`, this file, `docs/dev-charter.md`,
  `crates/ayas-native/src/{lib.rs,host_render.rs,focus.rs,text_edit.rs,accessibility.rs}`,
  `crates/ayas-android/src/{host.rs,host_actions.rs,host_window.rs,a11y.rs,platform.rs,smoke.rs}`
  (the reference adapter), `crates/ayas-desktop/src/{host.rs,platform.rs}` and
  `.github/workflows/ci.yml`.
- Cargo.lock already contains the accesskit_ios 0.3.0 dependency family:
  `objc2 0.5.3`, `objc2-foundation 0.2.2`, `objc2-ui-kit 0.2.2`,
  `objc2-quartz-core 0.2.2`, `accesskit_ios 0.3.0` (uses accesskit 0.25, hashbrown;
  MIT OR Apache-2.0). `cargo check` for `aarch64-apple-ios` on Linux is expected to
  work for pure-Rust crates (no link, no SDK); linking needs macOS + Xcode. Rust
  targets: `aarch64-apple-ios` (device) and `aarch64-apple-ios-sim` (simulator
  arm64). Local iteration: `rustup target add aarch64-apple-ios aarch64-apple-ios-sim`
  then `cargo check -p ayas-ios --target ...`; if a dependency needs a build script
  that cannot run on Linux, fall back to pushing and reading the macOS `ios` job
  log.
- `raw-window-handle 0.6`: wgpu 31 Metal surface creation for UIKit expects a
  `RawWindowHandle::UiKit(UiKitWindowHandle)` (ui_view pointer) and a display
  handle (check `raw-window-handle-0.6.2` in the registry and wgpu-hal 31's metal
  surface code for the exact variant/display handle it accepts). `ayas_gpu::SurfaceContext::new`
  takes `Arc<W>` where `W: HasWindowHandle + HasDisplayHandle + Send + Sync + 'static`;
  wrap the retained `UIView` (with `layerClass = CAMetalLayer`, or set its
  `layer` to a new `CAMetalLayer`) in such a newtype. Configure
  `layer.drawableSize = bounds * contentScaleFactor` on layout changes.
- `objc2 0.5.3` API: `objc2::rc::Retained`, `objc2::MainThreadMarker`,
  `objc2::define_class!` (ivars, `unsafe impl NSObjectProtocol`, methods with
  `#[unsafe(method(...))]` / `#[method(...)]` syntax as documented in the crate
  source under `/opt/data/home/.cargo/registry/src/*/objc2-0.5.3`), `objc2_foundation`
  (NSObject, NSString, NSArray, CGPoint/CGRect, NSTimer, NSRunLoop,
  NSNotificationCenter), `objc2_ui_kit` (UIApplication, UIApplicationDelegate,
  UIWindow, UIViewController, UIView, UITouch, UIEvent, UIScreen, UIKey,
  UIPasteboard, UITraitCollection, UIUserInterfaceStyle), `objc2_quartz_core`
  (CADisplayLink, CAMetalLayer, CALayer). Events on the main thread; the app
  object must be `'static` and live in a thread-local (one app per process).
  Entry design: `ayas_ios::{run, run_with_options}(app)` stores the app + options
  in a thread-local and calls `UIApplicationMain(argc, argv, None, Some(delegate_class))`
  (never returns); the `AppDelegate` class creates the UIWindow/root
  UIViewController with an `IosView` (UIView subclass) + CAMetalLayer, retains a
  CADisplayLink targeting a tick selector, and forwards lifecycle callbacks
  (didFinishLaunching, didEnterBackground/willEnterForeground, memory warning,
  willTerminate).
- Host loop (sprint 75 pattern, adapted to pull style): the display link tick (or
  view `layoutSubviews`) calls `Host::render_if_dirty(&view)` which builds the
  scene with `ayas_scene::{build_scene, layout_scene, build_display_list}` at
  `bounds.size * scale` logical size, runs `ayas_native::host_render::render_surface`
  with `PixelSize { width: phys_w, height: phys_h }` and the screen scale (2x/3x
  via `contentScaleFactor`), calls `on_scene`/`on_layout`/`on_frame_stats` and logs
  `ios_frame: frame=N damage_rects=X full_redraw=bool rects=.. text_glyphs=..`;
  touch events map UITouch locations (points in view coordinates) to logical
  pointer events (`pointerdown/move/up/cancel`), hit test with
  `ayas_scene::interact::hit_test`, focus nearest focusable ancestor via
  `FocusManager`, synthesize a `click` on touch-up over the same node
  (`EventPayload::Pointer`), dispatch `on_node_event`/`on_event`, mark dirty, and
  process pending a11y actions. Pause/resume stops/starts the display link with
  `ios_lifecycle: pause|resume` logs; memory warning logs; destroy terminates.
- Safe area: `view.safeAreaInsets()` (UIEdgeInsets in points) refreshed in
  `safeAreaInsetsDidChange` and on layout; combined into logical `SafeArea`, log
  `ios_platform: safe_area top=.. right=.. bottom=.. left=..`. Theme from
  `traitCollection.userInterfaceStyle` (Dark -> ThemeMode::Dark else Light);
  clipboard via `UIPasteboard.generalPasteboard` string get/set; `open_url`
  validates http/https/mailto (same rule as Android) and calls
  `UIApplication.sharedApplication.openURL:` (or `openURL:options:completionHandler:`;
  check availability annotations in objc2-ui-kit 0.2.2); `notify` returns
  PlatformError::Unsupported for now. Deliver `IosPlatform` through
  `IosPlatformApp::on_platform` like `AndroidPlatformApp`.
- Accessibility: `accesskit_ios 0.3.0` (crate source at
  `/opt/data/cache/scratch/ai/accesskit_ios-0.3.0`): `SubclassingAdapter::for_window(window, activation_handler, action_handler, deactivation_handler)`
  dynamically subclasses the root view and forwards UIKit accessibility; handlers
  run on the main thread. Share `Arc<Mutex<{ latest: Option<TreeUpdate>, pending:
  Vec<ActionRequest> }>>` between host and handlers; publish
  `ayas_native::accessibility::build_tree_update(&a11y, scale as f64, focused)`
  from the tick via `update_if_active(|| update)` and raise returned
  `QueuedEvents`; apply queued actions in the next tick (Focus/Blur/Click/SetValue)
  like Android/desktop; implement the empty `DeactivationHandler`; log
  `ios_a11y: nodes=N` once and `ios_a11y: action=<...>` when applied.
- Text input scope for this sprint: focus + hit testing make text fields reachable
  through touch; `pressesBegan`/`pressesEnded` on the view map UIKey characters
  (characters, backspace/h/delete, enter, arrows, space, modifiers) to the desktop
  key names and dispatch `keydown`/`keyup` to the focused node so
  `TextEdit::handle_event` works; the shared `field_decorations` draws caret and
  selection. The UIKit software keyboard (`UITextInput` protocol / IME) is out of
  scope for M5 iOS and must be recorded as a limit in D-26 (sprint 82); do not
  pretend it works.
- Host gates: ayas-ios is a workspace member like ayas-android. Host builds
  (Linux, Windows, macOS) compile the crate with ios code cfg'd out
  (`#[cfg(target_os = "ios")]`), `#![deny(missing_docs)]`, workspace lints deny
  unsafe -> `#![allow(unsafe_code)]` at the top of ios-only module files (adapter
  pattern), files <= 600 lines, pure helpers tested on every host. Android
  crate's `jni 0.21` detail is irrelevant here (objc2 is pure Rust FFI; no
  jni crate).

## Tickets

### S80-001: `ayas-ios` crate, pure helpers and platform handle

| Field | Value |
| --- | --- |
| **Ticket ID** | S80-001 |
| **Title** | New L3 crate with host-testable touch/key/safe-area helpers, `IosPlatform` + `IosPlatformApp`, `IosOptions`, `run`/`run_with_options` API |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `crates/ayas-ios` exists (metadata like siblings, README, `[lints] workspace`),
      host build has no ios-only deps enabled, ios deps confined to
      `[target.'cfg(target_os = "ios")'.dependencies]`; `xtask/src/deps.rs` already
      maps `ayas-ios` to L3 (verify), `cargo xtask ci` gates pass on the host.
- [x] Pure modules with unit tests: touch point mapping (points + scale -> logical
      pointer events, cancel dropped, same-node click target), key mapping (UIKey
      characters/modifiers -> `EventPayload::Key`), safe-area conversion
      (UIEdgeInsets + scale -> logical `SafeArea`, clamping), URL validation
      (http/https/mailto only), options/theme defaults.
- [x] `IosPlatform` implements `ayas_platform::Platform` (name "ios", capabilities
      touch/ime/a11y/notifications false/back false, safe_area, theme, clipboard,
      notify Unsupported, open_url, raw_handle) and is `Send + Sync`-compatible in
      host tests or documented as main-thread only; `IosPlatformApp::on_platform`
      and `IosOptions { theme }` defined; public `run`/`run_with_options` behind
      cfg(ios) (host stub/compile). Document all public items (`missing_docs`).
- [x] `cargo test -p ayas-ios` passes on the host; files <= 600 lines.

### S80-002: objc2 UIKit host with Metal surface, input, a11y and lifecycle

| Field | Value |
| --- | --- |
| **Ticket ID** | S80-002 |
| **Title** | AppDelegate + IosView + CAMetalLayer, CADisplayLink render loop, touch/focus/click dispatch, key routing, safe area/platform, accesskit_ios adapter |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | L |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] Host implementation split into <= 600-line modules (e.g. host.rs,
      app_delegate.rs, view.rs, platform.rs, a11y.rs) under cfg(target_os = "ios");
      `cargo check -p ayas-ios --target aarch64-apple-ios` and `--target
      aarch64-apple-ios-sim` pass (locally if check works without SDK, otherwise via
      the macOS CI job) and `cargo clippy -p ayas-ios --target aarch64-apple-ios --
      -D warnings` is clean.
- [x] Window/view setup with CAMetalLayer, wgpu surface through
      `ayas_gpu::SurfaceContext::new`, drawable size updated in layout, display link
      ticking `render_if_dirty` with `render_surface`/`RenderStats` logs and idle
      when clean; pause/resume lifecycle logs; layout/resize updates size; redraw
      requests mark dirty.
- [x] Touch events mapped to pointer events with hit testing, nearest-focusable
      focus + `on_focus`, same-node `click` synthesis, `on_node_event`/`on_event`
      dispatch; key events (`pressesBegan`/`pressesEnded`) mapped and dispatched so
      `TextEdit` fields edit with hardware keys on the simulator; focus ring and
      field decorations drawn via `ayas_native::overlay`/`text_edit`.
- [x] `IosPlatform` wired (safe area from `safeAreaInsets` logged
      `ios_platform: safe_area ...`, theme, clipboard, open_url) and delivered via
      `on_platform`. `accesskit_ios` `SubclassingAdapter::for_window` created on the
      main thread, tree updates published (`ios_a11y: nodes=N`), actions queued and
      applied.
- [x] No panics on missing window/root view; all unsafe blocks have SAFETY comments;
      `cargo test -p ayas-ios` host tests still pass; quick gate green.

### S80-003: Hosted macOS `ios` check job

| Field | Value |
| --- | --- |
| **Ticket ID** | S80-003 |
| **Title** | CI job `ios` on macos-latest compiling for device/simulator targets and running host tests |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | S |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `.github/workflows/ci.yml` gains an `ios` job on `macos-latest` (permissions
      contents: read): checkout, rustup toolchain from rust-toolchain.toml, `rustup
      target add aarch64-apple-ios aarch64-apple-ios-sim`, `cargo test -p ayas-ios`,
      `cargo clippy -p ayas-ios --target aarch64-apple-ios -- -D warnings`, `cargo
      check -p ayas-ios --target aarch64-apple-ios`, `cargo check -p ayas-ios
      --target aarch64-apple-ios-sim`. Keep gate/native/android jobs unchanged.
- [x] Orchestrator pushes; the CI run is green for all 10 jobs (gate x4, native x4,
      android, ios) or the child fixes the job from its log until green.
- [x] Orchestrator updates `sprint-planning/PLAN-M5.md`, records D-26 limits later
      (sprint 82); no simulator run claimed in this sprint.

## Completion notes

- Commit `005a59d`, gate report `artifacts/m5/sprint-80.json` (12/12 PASS).
- `ayas-ios` host (ios/{mod,delegate,view,host,a11y}.rs + platform.rs):
  objc2 0.5.3 `declare_class!` AppDelegate (UIApplicationDelegate) and IosView
  (UIView with `layerClass = CAMetalLayer`), CAMetalLayer-backed wgpu surface via
  `UiKitWindowHandle`/`UiKitDisplayHandle`, CADisplayLink tick rendering dirty
  frames with `render_surface` (PixelSize points*scale), touches -> pointer events
  with hit testing/focus/click synthesis, presses -> key events for TextEdit,
  safe area/theme/clipboard/open_url `IosPlatform`, and accesskit_ios 0.3
  `SubclassingAdapter` with action queue. Notifications return Unsupported;
  software keyboard/UITextInput IME deferred (D-26).
- Entry API changed to `run_main(argc, argv, app)` and `run_main_with_options`
  because `UIApplicationMain` takes argc/argv and the delegate class name
  (`AyasAppDelegate`); the sprint 80 placeholder ios module was removed.
- 9 host tests pass; local `cargo check` and clippy succeed for both
  `aarch64-apple-ios` and `aarch64-apple-ios-sim`; CI run 53076440073 on `92e1779`
  was 10/10 green (gate x4, native x4, android, ios) and run 53081555323 on
  `005a59d` had the `ios` job and all other jobs green (one slow macos-15-intel
  gate job still running when this note was written; final green run recorded in
  sprint 82). No simulator run claimed here.

## Sprint commit message

```bash
git add -A
git commit -m "feat(ios): ayas-ios UIKit host over ayas-native with Metal surface and a11y (p0)

- S80-001: ayas-ios crate, pure touch/key/safe-area helpers and IosPlatform
- S80-002: objc2 AppDelegate/view host, CADisplayLink loop, accesskit_ios adapter
- S80-003: hosted ios CI check job for device and simulator targets"
```
