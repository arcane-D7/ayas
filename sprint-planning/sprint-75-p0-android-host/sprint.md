# Sprint 75: P0 Android host core

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Android host core |
| **Sprint Goal** | Replace the sprint 73 spike with a real `AndroidHost` built on `ayas-native`: NativeActivity lifecycle, density-aware layout, touch input with hit testing and click synthesis, focus tracking and damage-driven redraw through the shared `render_surface` helper with `RenderStats` logging, proven on redroid15 with a tap test |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature |
| **Primary Owner** | Hermes orchestrator (writer subagent batch) |
| **Source** | `sprint-planning/PLAN-M5.md` sprint 75; PRD section 7.9 FR-P3 |
| **Depends On** | Sprints 73, 74 |
| **Status** | ✅ Complete, commit 69ad083 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

- `cargo xtask ci --report artifacts/m5/sprint-75.json` (twelve gates)
- `cargo clippy -p ayas-android --target aarch64-linux-android -- -D warnings`
- `ANDROID_NDK_HOME=/opt/data/android/android-ndk-r27c CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$PWD/tools/android/ndk-linker.sh cargo build -p ayas-android --features smoke --target aarch64-linux-android`
- `tools/android/build-apk.sh <out.apk>` then `tools/android/adb.sh install/launch/logcat/screencap`

## Sprint Goal Statement

Sprint 73 proved one window and two clear-coloured frames on redroid15, and sprint 74
moved the host-neutral logic into `ayas-native`. The real Android adapter now needs
the same event and redraw loop as desktop: take a NativeActivity lifecycle, read the
display density from `AndroidApp::config().density()`, lay out the `NativeApp` tree
in logical pixels, dispatch touches through `ayas_scene::interact::hit_test` and the
focus manager, synthesize a `click` when pointerdown and pointerup land on the same
node, and paint damage frames through `ayas_native::host_render::render_surface`.
The sprint ends with a `smoke` feature app whose button counts taps, driven by
`adb shell input tap` on redroid15, with the frame stats in logcat.

## Environment context (verified 2026-12-31)

- Repo `/opt/data/workspace/ayas`, branch `main` at `26c2bc7`. Read
  `sprint-planning/PLAN-M5.md`, this file, `docs/dev-charter.md`,
  `crates/ayas-native/src/lib.rs`, `crates/ayas-native/src/host_render.rs`,
  `crates/ayas-desktop/src/host.rs` (reference loop) and `crates/ayas-android`.
- `android-activity 0.6.2` (`native-activity` feature) API seen in the registry:
  `AndroidApp::{poll_events(timeout, cb), native_window() -> Option<NativeWindow>,
  config() -> ConfigurationRef, content_rect(), window_insets(kind),
  input_events_iter(), create_waker()}`. `ConfigurationRef::density() -> Option<u32>`
  returns screen dpi; logical scale is `dpi / 160.0` (redroid 320 dpi gives 2.0;
  fall back to 1.0 when `None`). `MainEvent` variants: `InitWindow`,
  `TerminateWindow`, `WindowResized`, `RedrawNeeded`, `ContentRectChanged`,
  `GainedFocus`, `LostFocus`, `ConfigChanged`, `LowMemory`, `Start`, `Resume`,
  `SaveState`, `Pause`, `Stop`, `Destroy`, `InsetsChanged`, `Wake`, `Timeout`,
  `Main` (wrapped in `PollEvent::Main`). Touch arrives as `input::MotionEvent`
  inside `app.input_events_iter()` after `MainEvent::InputAvailable`; it exposes
  `action()`, `pointer_index()`, `pointer_at(index)` with x/y, and pointer id.
  Check the exact enum names in `~/.cargo/registry/src/*/android-activity-0.6.2/src/input.rs`.
- Host is arm64 with no KVM. `tools/android/ndk-linker.sh` runs NDK clang via Docker
  (`/srv/hermes-vm/data:/opt/data`); NDK lives at `/opt/data/android/android-ndk-r27c`.
  `tools/android/build-apk.sh [OUT]` bridges packaging through the `android-build`
  container (slow under QEMU, minutes); `tools/android/adb.sh
  install|launch|logcat|screencap` talks to redroid15 at `172.17.0.4:5555`
  (`adb -s 172.17.0.4:5555 logcat -c` clears the buffer; add a `clear` subcommand
  if useful). redroid is 720x1280 physical, 320 dpi, so logical viewport is 360x640.
- The spike in `crates/ayas-android/src/host.rs` (128 lines) creates a wgpu surface
  from a `Window(Arc<NativeWindow>)` wrapper implementing raw-window-handle 0.6,
  renders a scene with `ayas_gpu::Renderer::with_format` and logs with `android_logger`
  (tag `ayas`). Reuse the wrapper; replace the spike loop with the real host.
- Logging: `android_logger` + `log`; `eprintln!` does not reach logcat. Keep the
  existing line prefix style `android_<event>: key=value ...`.
- Gate rules: files <= 600 lines, `#![deny(missing_docs)]`, local
  `#[allow(unsafe_code)]` with SAFETY comments, no em/en dash, English only.
  `ayas-scene`'s font discovery now has an Android arm (`/system/fonts` Roboto and
  Droid Sans; redroid finds 3 fonts).
- Desktop reference behaviour in `crates/ayas-desktop/src/host.rs`: `hit_test(scene,
  layout, Point)` from `ayas_scene::interact`; focusable ancestor via
  `ayas_native::focus::nearest_focusable_ancestor`; `FocusManager::focus_if_focusable`,
  `handle_key`, `apply_focus` calling `app.on_focus`; `on_node_event` for targeted
  events and `on_event` fallback; `render_surface` with `PixelSize { width, height }`,
  `scale`, `list`, `previous`, `layout`; `on_frame_stats(&stats)`, `on_scene`,
  `on_layout`; focus ring overlay via `ayas_native::overlay` if the desktop host does
  it (mirror what is feasible in the same order).

## Tickets

### S75-001: Android touch, density and click mapping helpers

| Field | Value |
| --- | --- |
| **Ticket ID** | S75-001 |
| **Title** | Host-testable mapping from Android motion data to Ayas events, density scale and tap click target |
| **Priority** | P0 |
| **Type** | Feature / Test |
| **Estimated Effort** | S |
| **Status** | 🔄 Planned |

#### Context

`android-activity`'s `MotionEvent` cannot be built on the host, so the host code reads
it and passes plain values into a pure module in `crates/ayas-android/src/` (e.g.
`touch.rs`), which is unit tested on Linux.

#### Acceptance Criteria

- [x] Pure helpers with docs and unit tests:
  - `density_scale(dpi: Option<u32>) -> f32` (dpi / 160.0, finite and clamped to a
    sane range, fallback 1.0 when `None` or 0),
  - touch mapping producing `pointerdown`, `pointermove`, `pointerup` (and dropping
    `cancel`) `ayas_core::Event`s with logical coordinates divided by scale, matching
    the `EventPayload::Pointer { x, y, button }` shape desktop uses (`button: 0` for
    touch),
  - `click_target(press: Option<SceneNodeId>, release: Option<SceneNodeId>) -> Option<SceneNodeId>`
    returning the node only when both hits are the same node (no click on drag off).
- [x] Tests cover density 320 -> 2.0, missing/zero dpi -> 1.0, physical 720x1280 at
  scale 2.0 -> logical 360x640, all touch actions, and click synthesis on same/different
  nodes.
- [x] `cargo test -p ayas-android` passes on the host.

### S75-002: Real `AndroidHost` over `ayas-native` with tap handling

| Field | Value |
| --- | --- |
| **Ticket ID** | S75-002 |
| **Title** | NativeActivity event loop, lifecycle, render loop, focus and touch dispatch, smoke app under the `smoke` feature |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | L |
| **Status** | 🔄 Planned |

#### Context

Public contract: `AndroidApp` trait is `ayas_native::NativeApp`; `run(app)` and
`run_with_options(app, options)` plus an `AndroidOptions` type (at least the theme
or a default theme; mirror `DesktopOptions` where sensible). The host loop lives in
`crates/ayas-android/src/host.rs` (split submodules to stay under 600 lines per file;
`src/lib.rs` re-exports the public API behind the existing cfg structure where
needed so host builds still compile). The `smoke` cargo feature exposes the
`android_main` NativeActivity entry (`#[cfg(all(target_os = "android", feature = "smoke"))]`
is fine) running a `SmokeApp` that renders a heading "Ayas Android", a counter label
"Taps: N" and a full-width button-like box "Tap me" (a `Node::element("button")`
with classes such as `m-6 p-6 bg-primary text-white text-3xl`), and increments N on
any `click` event on the button node (or any click if identifying the node is hard,
but prefer the button node) logging `android_smoke: click count=N`. Default features
stay empty so the lib alone builds on the host and for the previous spike flow.

#### Acceptance Criteria

- [x] Feature `smoke` in `crates/ayas-android/Cargo.toml`; `cargo build -p ayas-android
      --features smoke --target aarch64-linux-android` produces `libayas_android.so`
      exporting `android_main`; the normal `cargo check`/clippy for host and Android
      target still pass (`-D warnings`).
- [x] Lifecycle handling with info logs: `InitWindow` creates the surface/renderer and
      logs `android_lifecycle: init_window width=.. height=..`, `TerminateWindow`
      releases surface/frame and logs `terminate_window`, `WindowResized` and
      `ContentRectChanged` resize and log `resize width=.. height=..`,
      `ConfigChanged` recomputes scale and logs `config_changed dpi=.. scale=..`,
      `Pause`/`Resume` stop and restart rendering with logs, `LowMemory` logs,
      `Destroy` exits the loop cleanly. A null native window is handled without
      panicking.
- [x] Redraw path uses `ayas_scene` (`build_scene`, `layout_scene`, `build_display_list`),
      then `ayas_native::host_render::render_surface` with `PixelSize` and the density
      scale; reports `RenderStats` to `app.on_frame_stats`, calls `on_scene`, `on_layout`,
      updates the previous list, and logs `android_frame: frame=N damage_rects=X
      full_redraw=bool rects=.. text_glyphs=..` for every presented frame. Rendering is
      driven by `RedrawNeeded`, input (with dirty flag), resize and focus changes; no
      busy loop while paused.
- [x] Touch: motion events map through S75-001; `pointerdown`/`pointermove`/`pointerup`
      are hit tested with `ayas_scene::interact::hit_test`; pointerdown on a focusable
      node updates the focus manager and calls `app.on_focus` (log `android_focus:
      node=<debug id or none>`); events go to `app.on_node_event(target, event)` or
      `app.on_event(event)` when nothing is hit; a `click` event (pointer payload at the
      release point) is synthesized on pointerup when press and release hit the same
      node and sent with `on_node_event`; focus ring overlay follows the desktop host
      when present in `ayas_native::overlay`.
- [x] `SmokeApp` shows heading, counter and button; on click it increments the counter,
      logs `android_smoke: click count=N` and requests a redraw; logs
      `android_smoke: ready frames=2` once two frames have been presented (the `ready`
      line replaces the sprint 73 `frames_rendered=2 status=presented` line).
- [x] Host tests for the new logic that is host-testable stay green; clippy for the
      Android target is clean; no file over 600 lines.

### S75-003: Redroid15 proof of lifecycle, tap and damage redraw

| Field | Value |
| --- | --- |
| **Ticket ID** | S75-003 |
| **Title** | Run the smoke APK on redroid15, tap the button with adb, capture before/after screenshots and logs twice |
| **Priority** | P0 |
| **Type** | Test / Evidence |
| **Estimated Effort** | S |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] APK built with the `smoke` feature installs and launches; logcat shows
      `android_lifecycle: init_window`, `android_frame: frame=...` lines with real
      `RenderStats`, `android_smoke: ready frames=2`, and the SwiftShader Vulkan adapter
      line; no panic or crash.
- [x] `adb shell input tap <x> <y>` on the button centre yields `android_smoke: click
      count=1`, a new `android_frame` with damage accounting (cached/partial or full
      redraw) and a second tap yields `count=2`; tapping outside the button (e.g. the
      empty area) does not increment. Report the coordinates used and why (logical
      x scale).
- [x] Screenshots `android-host-before.png` (Taps: 0) and `android-host-after.png`
      (Taps: 1 or 2) saved to `/opt/data/cache/scratch/` from real screencaps; both
      show the rendered heading, counter and button; the orchestrator copies them to
      `artifacts/m5/` and checks them visually.
- [x] Pressing Home and relaunching via adb produces `android_lifecycle: pause` and
      `resume`/`init_window` lines without a crash; a second full install-and-tap run
      reproduces the same log lines. Logs saved to `/opt/data/cache/scratch/android-host-run1.log`
      and `android-host-run2.log`.
- [x] `cargo xtask ci --quick` passes before reporting (the orchestrator runs the full
      12-gate before the commit).

## Completion notes

- Commit `69ad083`, gate report `artifacts/m5/sprint-75.json` (12/12 PASS).
- `AndroidHost` over `ayas-native`: lifecycle (init/terminate window, resize,
  config, pause/resume, low memory, destroy), density scale from
  `app.config().density()` (320 dpi -> 2.0), scene/a11y/focus pipeline, touch
  hit testing, click synthesis on same-node down/up, `render_surface` damage
  frames and `RenderStats` logs. `smoke` feature app with counter.
- Density scaling fix in shared code: `DisplayList::scaled` scales rects,
  radii, shadows, text, glyphs, images, clips and layers; `render_surface`
  renders the scaled list at physical scale while `diff_in` stays logical.
  Desktop behaviour at scale 1.0 is unchanged.
- Tools: `build-apk.sh` signs natively on the host with the arm64 JRE and
  `apksigner.jar` (about 1.5 s instead of ~16 min under QEMU) with a stable
  debug keystore outside the repo; `adb.sh` retries install after uninstalling
  on signature mismatch and has a `clear` subcommand.
- Redroid15 run (720x1280, 320 dpi): both runs log `init_window width=720
  height=1280`, `ready frames=2`, taps at (360, 290) -> `click count=1` then
  `count=2` with `android_frame: damage_rects=1 full_redraw=false rects=2
  text_glyphs=22`; tap outside at (360, 1100) does not increment; HOME and
  relaunch log `pause`, `terminate_window`, `resume`, `init_window`.
- Screenshots `artifacts/m5/android-host-before.png` (Taps: 0) and
  `android-host-after.png` (Taps: 2) show the blue app full screen with heading,
  counter and button; excerpts in `artifacts/m5/android-host-run{1,2}-excerpt.log`.

## Sprint commit message

```bash
git add -A
git commit -m "feat(android): real NativeActivity host with touch, focus and damage redraw (p0)

- S75-001: touch, density and click-target mapping helpers with tests
- S75-002: AndroidHost over ayas-native, lifecycle, smoke app under the smoke feature
- S75-003: redroid15 tap, damage frame and lifecycle evidence"
```
