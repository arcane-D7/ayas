# M5 mobile evidence index

M5 covers sprints 73-82 (2026-12-31 to 2027-01-01). Every sprint closed with the
twelve-gate `cargo xtask ci` report under `artifacts/m5/sprint-NN.json`; CI runs on
the closing commits are listed below. Android runtime proof runs on the VM's
redroid15 container; iOS runtime proof runs on GitHub-hosted `macos-latest` runners
with the iPhone Simulator.

## Sprints

- 73 (Android build spike): `ayas-android` cdylib, NDK linker wrapper, Gradle-free
  APK packaging; `tools/android/`; `android-window.png` shows the first painted
  surface on redroid15.
- 74 (shared native core): `ayas-native` L2 extraction (focus, text edit, shortcuts,
  menus, overlay, accessibility mapping, render helpers, `NativeApp`), desktop
  re-exports.
- 75 (Android host): NativeActivity host, density scaling via `DisplayList::scaled`,
  touch hit testing and click synthesis, damage redraw; `android-host-before.png`,
  `android-host-after.png`, `android-host-run1.log`, `android-host-run2.log`.
- 76 (text and IME): `TextEdit` input, soft keyboard show/hide, hardware keys, IME
  events, caret/selection decorations, `state.json`; `android-ime-*.png`,
  `android-ime-*.log`.
- 77 (platform and a11y): JNI safe area, clipboard, Toast, valid `open_url`,
  haptics, permissions, back handling; `accesskit_android` tree dumped with
  `uiautomator` (`android-platform.png`, `android-a11y.xml`, logs).
- 78 (Android demo): `examples/android-demo` rsx! list app with JSON state and
  `tools/android/redroid-smoke.sh`; two scripted runs (`android-demo-start.png`,
  `android-demo-done.png`, `android-demo-run1.log`, `android-demo-run2.log`).
- 79 (Android CI): hosted `android` job on `ubuntu-latest` (SDK 34 / NDK r27c
  preinstalled) runs Android clippy, builds the demo APK and uploads
  `android-demo-apk`; run 53073647332 on `7a98b1c` green (9/9 jobs), APK 52,138,432
  bytes with v2/v3 signatures verified.
- 80 (iOS crate and host): `ayas-ios` host compiled for `aarch64-apple-ios` and
  `aarch64-apple-ios-sim`; hosted `ios` job added; run 53076440073 on `92e1779` green
  (10/10 jobs).
- 81 (iOS demo and simulator CI): `examples/ios-demo`, `tools/ios/*`, `ios` job runs
  the app on an iPhone simulator and uploads `ios-demo-evidence`; run 53092942914 on
  `6390adf` had the `ios` job green with `ios-window.png` (158,011 bytes) and
  `ios-run.log` copied to this directory.
- 82 (M5 close): ADR D-26, CHANGELOG, README iOS section and limits, PRD M5 row,
  PLAN-M5 header and rows, this index, final gate `sprint-82.json`.

## Runtime log highlights

Android (redroid15, Android 15 arm64, 720x1280 @ 320 dpi, SwiftShader Vulkan):
`android_scene: font_catalog_entries=3`, `android_frame: frame=6 damage_rects=1
full_redraw=false rects=2 text_glyphs=22`, `android_smoke: click count=1|2`,
`android_back: handled|system`, `android_a11y` services; demo smoke asserts JSON
state after every step (`adds=1` Milk, `adds=2` Bread, `done=true`, relaunch
`loaded items=2`).

iOS (iPhone 17 simulator, iOS 26, Metal Bgra8UnormSrgb):
`ios_platform: safe_area top=62 right=0 bottom=34 left=0`,
`ios_a11y: nodes=14`,
`ios_frame: frame=1 damage_rects=0 full_redraw=true rects=4 text_glyphs=51`,
`ios_demo: ready frames=2`, `ios_frame: frame=2 damage_rects=0 full_redraw=false
rects=0 text_glyphs=0`.

## Limits

- Android: software Vulkan only (no hardware device run); `open_url` needs a VIEW
  handler (WebView shell on redroid); predictive back is not opted in; first touch
  pointer only.
- iOS: simulator on hosted macOS runners only (no hardware iPhone run, device
  signing needs an Apple team); software keyboard / `UITextInput` IME,
  notifications and a back gesture are not implemented; legacy AppDelegate window
  lifecycle (no scene manifest); first touch pointer only; `wgpu-hal` carries a
  vendored simulator patch under `vendor/wgpu-hal`.
- Hosted macOS Intel (`macos-15-intel`) gate jobs can queue for a long time; the
  Linux, Windows, macOS arm64 and iOS jobs complete first.
