# PLAN-M5: Ayas mobile (Android, then iOS)

Status: Complete (sprints 73-82, 2026-12-31 to 2027-01-01); Android runtime proof on
redroid15, iOS Simulator proof on hosted macOS CI. Source: PRD section 12 M5 row (`ayas-android`
(redroid15), then `ayas-ios`, exit criterion demo apk with native UI) and section
7.9 / FR-P3 (native activity, safe-area, back gesture, IME, a11y via accesskit,
permissions). Carries the limits deferred by PLAN-M4 and PLAN-M4.1: soft keyboard on
Android, mobile platform services, and iOS support on a Mac.

## Rules

- Same as PLAN-M4: one sprint = one `feat(...)`/`fix(...)` commit plus
  `docs(sprint-NN): record completion hash`, push to `main`; every sprint closes
  with `cargo xtask ci --report artifacts/m5/sprint-NN.json` green (12 gates); a
  gate that cannot run is FAIL, never SKIP; 100% of tickets; one writer subagent per
  sprint; English; no em/en dash; files <= 600 lines; tests for every behaviour
  change; existing templates and CLI gate stay green.
- Mobile runtime checks that need a device: Android runs on the VM `redroid15`
  container (Android 15, arm64-v8a, software Vulkan `pastel`, adb driven through the
  `android-build` container); iOS runs on GitHub-hosted `macos-latest` runners (Xcode
  and iOS Simulator). Android APK builds run in CI (`ubuntu-latest` with the
  preinstalled Android SDK/NDK) and locally through `tools/android/`. The VM has no
  KVM and no x86_64 loader, so redroid stays a VM-only runtime, not a hosted CI job.
- Evidence goes to `artifacts/m5/` (logs, screenshots, saved JSON). A claim without
  an artifact is not delivered.
- `unsafe` is allowed only in `ayas-android` and `ayas-ios` (JNI/objc2), every unsafe
  block with a SAFETY comment. Host builds and host tests must compile on the VM;
  Android-only and iOS-only dependencies stay under target cfg dependencies.
- Layer law: `ayas-native` is L2 (host-neutral native core shared by desktop, Android
  and iOS), `ayas-android` and `ayas-ios` are L3 adapters. Update
  `xtask/src/deps.rs`, `tools/reserve-crates.sh`, PRD section 5.1 and the review layer
  table when a crate lands.

## Sprints

| Sprint | Name | Type | Exit evidence | Status |
| --- | --- | --- | --- | --- |
| 73 | Android build spike | feat | `crates/ayas-android` in the workspace with android-activity NativeActivity entry and a wgpu Vulkan surface; `tools/android/` builds a signed debug APK without Gradle; the APK runs on redroid15, logs `frames_rendered=2 status=presented`, screenshot `artifacts/m5/android-window.png`; host gate 12/12 | ✅ Complete |
| 74 | Shared native core crate | refactor | `ayas-native` L2 crate holds the host-neutral modules (focus, text edit + decorations, shortcuts, menus, overlay, a11y builder, damage/redraw helpers) and the `NativeApp` trait; `ayas-desktop` re-exports them, desktop smokes and all portable tests stay green; deps law updated | ✅ Complete |
| 75 | Android host core | feat | `AndroidApp` host over `ayas-native`: lifecycle (init/terminate window, resize, content rect, config, pause/resume/destroy), density and scale, touch pointer input, hit-tested dispatch, focus, damage-driven redraw with `RenderStats`; `android_smoke` presents two frames on redroid and prints stats | ✅ Complete |
| 76 | Android text and IME | feat | soft keyboard through android-activity `TextInputState`/`show_soft_input`/`hide_soft_input`/`set_ime_editor_info`, hardware key events, `TextEdit` routing with caret and selection decorations, focus request; redroid interaction edits text and the saved state matches | ✅ Complete |
| 77 | Android platform services and a11y | feat | safe area from window insets and content rect, back handling, clipboard, notify (Toast), open_url (ACTION_VIEW), haptics (Vibrator), runtime permission helpers; `accesskit_android` adapter publishing the scene a11y tree (uiautomator dump shows labels); unit tests and redroid checks | ✅ Complete |
| 78 | Android demo and evidence | feat | `examples/android-demo` native `rsx!` app (list, field, button) with an APK; `tools/android/redroid-smoke.sh` installs, taps and types through adb, verifies the saved JSON twice, records screenshots and logs in `artifacts/m5/`; README Android section | ✅ Complete |
| 79 | Android CI and M5 Android close | docs/devops | CI job `android` on ubuntu-latest builds the demo APK with the preinstalled SDK/NDK and uploads it; ADR D-25 (Android host, toolchain, redroid runtime limits); CHANGELOG; plan rows closed; gate matrix and CI green | ✅ Complete |
| 80 | iOS crate and host | feat | `ayas-ios` L3 crate over `ayas-native`: objc2-ui-kit host (UIWindow/UIView, CADisplayLink loop, touch events, lifecycle, safe area), wgpu Metal surface, `accesskit_ios` adapter, `TextEdit` routing; host pure tests; cross-check `cargo check -p ayas-ios --target aarch64-apple-ios` on macOS CI | ✅ Complete |
| 81 | iOS demo and CI | feat | `examples/ios-demo` (Rust staticlib plus thin ObjC main) built on `macos-latest`, installed and launched in the iOS Simulator, screenshot `artifacts/m5/ios-window.png` and logs uploaded by a CI `ios` job; local cross-check bounds documented | ✅ Complete |
| 82 | M5 close | docs | ADR D-26 (mobile milestone), README limits (Android verified on redroid, iOS on hosted simulator), PLAN-M5 header and rows reconciled against git, `artifacts/m5/evidence.md`, final gate and all CI jobs green | ✅ Complete |

## Out of scope

- Mobile web/WebView paths: native GPU rendering is the product (PRD non-goal).
- Play Store and App Store publishing, production signing keys, push notifications,
  background services, native animations timeline, RTL/bidi beyond parley defaults.
- Real Android/iOS hardware: Android is verified on redroid15, iOS on the hosted
  simulator; hardware runs stay an owner activity.
- iOS Rust linking on Linux: only compile checks run on the VM; links and simulator
  runs happen on macOS runners (PRD 7.9 limitation).
