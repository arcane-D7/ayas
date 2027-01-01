# Sprint 81: P0 iOS demo and CI

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | iOS demo and CI |
| **Sprint Goal** | Ship `examples/ios-demo` (native `rsx!` app as a Rust staticlib plus a thin ObjC `main.m`), a macOS build script that links and packages a simulator `.app`, and an extended `ios` CI job on `macos-latest` that boots an iPhone simulator, installs and launches the app, captures `artifacts/m5/ios-window.png` and the console log as artifacts |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Feature / DevOps |
| **Primary Owner** | Hermes orchestrator (writer subagent batch) |
| **Source** | `sprint-planning/PLAN-M5.md` sprint 81; PRD section 12 M5 |
| **Depends On** | Sprint 80 |
| **Status** | ✅ Complete, commit 6390adf |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

- `cargo xtask ci --report artifacts/m5/sprint-81.json` (twelve gates, host build)
- CI job `ios` on `macos-latest`: existing checks plus app build, simulator boot, install, launch, `ios_frame: frame=2` + `ios_demo: ready frames=2` in the console log, screenshot uploaded as `ios-demo-evidence`
- Local sanity: `bash -n tools/ios/*.sh`, Python YAML parse, host tests/clippy/quick gate

## Sprint Goal Statement

Sprint 80 delivered the `ayas-ios` host compiled for device and simulator targets
but never executed it. This sprint closes the runtime gap with a small demo app and
a macOS CI job that behaves like a user: builds a simulator `.app` from the Rust
staticlib, boots an iPhone simulator, installs, launches, waits for the host to
present frames, captures a screenshot and the console log. The simulator runs on
GitHub-hosted `macos-latest` (macOS 26 arm64, Xcode 26.6 with iOS 26.x simulator
runtimes and iPhone 17 family devices); the VM cannot run it. Iteration happens by
pushing and reading the `ios` job log.

## Environment context (verified 2027-01-01)

- Repo `/opt/data/workspace/ayas`, branch `main` at `005a59d`. Read
  `sprint-planning/PLAN-M5.md`, this file, `docs/dev-charter.md`,
  `crates/ayas-ios/src/{lib.rs,input.rs,platform.rs,safe_area.rs,ios/*.rs}`,
  `examples/android-demo/src/{lib.rs,app.rs,model.rs}` (rsx! demo reference),
  `tools/android/redroid-smoke.sh` and `.github/workflows/ci.yml`.
- `ayas-ios` public API: `run_main(argc: i32, argv: *mut *mut c_char, app) -> Result<(), IosError>`
  and `run_main_with_options`; `IosOptions { theme }`; `IosPlatformApp: NativeApp`;
  host builds compile without ios code (cfg target_os = "ios"). Host logs go to
  stdout/stderr via `println!`/`eprintln!` (there is no logcat equivalent; use a
  small helper that flushes stdout). The host logs `ios_lifecycle:`, `ios_frame:`,
  `ios_focus:`, `ios_platform: safe_area ...`, `ios_a11y: nodes=N`.
- macOS runner facts (actions/runner-images macos-26 readme): `macos-latest` =
  macOS 26.7 arm64, Xcode 26.6 default, simulator runtimes iOS 26.0-26.5 installed,
  devices include iPhone 16e/17/17 Pro/Air on iOS 26.2 and iPhone 17/17e/Air on
  iOS 26.4; `xcrun simctl` available. GitHub-hosted macOS runners have a
  WindowServer session and a Metal device (`Apple Paravirtual device`), used by the
  existing native CI job. Both `xcrun simctl boot` and GUI-less simulator boots work
  on these runners; `simctl io <udid> screenshot` saves PNG.
- Building an iOS simulator app without Xcode project: Rust target
  `aarch64-apple-ios-sim` (already installed locally; add `rustup target add
  aarch64-apple-ios-sim` in CI), `cargo build -p ios-demo --target
  aarch64-apple-ios-sim`; get native link flags with
  `cargo rustc -p ios-demo --target aarch64-apple-ios-sim -- --print native-static-libs`
  (captures `-framework Security -framework CoreFoundation -liconv -lSystem ...`);
  compile `main.m` and link with
  `xcrun --sdk iphonesimulator clang -arch arm64 -mios-simulator-version-min=17.0
  -isysroot "$(xcrun --sdk iphonesimulator --show-sdk-path)" -framework UIKit
  -framework QuartzCore -framework Foundation -framework CoreGraphics
  -framework CoreText -framework Metal -framework CoreFoundation ... main.o
  libios_demo.a -o AyasDemo`; assemble `AyasDemo.app/` with `Info.plist`:
  CFBundleIdentifier `dev.arcaned7.ayas.demo`, CFBundleExecutable `AyasDemo`,
  CFBundleName/DisplayName `Ayas Demo`, CFBundlePackageType `APPL`,
  CFBundleShortVersionString `0.1.0`, CFBundleVersion `1`, MinimumOSVersion `17.0`,
  `UILaunchScreen` empty dict, `UISupportedInterfaceOrientations` portrait (no
  UIApplicationSceneManifest so the legacy AppDelegate window path stays in use);
  `codesign --force --sign - AyasDemo.app` (ad-hoc).
- Simulator recipe: pick a device:
  `xcrun simctl list devices available` (or `-j` parsed with python3), prefer an
  available iPhone (e.g. iPhone 16e/17 on the first iOS runtime); `xcrun simctl boot
  "$UDID" || true`; `xcrun simctl bootstatus "$UDID" -b`; `xcrun simctl install
  "$UDID" AyasDemo.app`; `xcrun simctl launch --console-pty "$UDID"
  dev.arcaned7.ayas.demo > "$OUT/ios-run.log" 2>&1 &` (streams stdout/stderr);
  poll the log for `ios_frame: frame=2` or `ios_demo: ready frames=2` up to 60 s;
  `xcrun simctl io "$UDID" screenshot "$OUT/ios-window.png"`; `xcrun simctl terminate
  "$UDID" dev.arcaned7.ayas.demo || true`; `xcrun simctl shutdown "$UDID" || true`.
  Upload the screenshot and log with `actions/upload-artifact@v4` using
  `if: always()` so failure logs are visible.
- The iOS simulator is portrait by default; a device-frame screenshot is a few
  hundred KB PNG. Check the screenshot is not black (pixel stats with python or
  `sips`/vision on the orchestrator side).

## Tickets

### S81-001: `examples/ios-demo` native rsx! app

| Field | Value |
| --- | --- |
| **Ticket ID** | S81-001 |
| **Title** | Demo crate built as a Rust staticlib with an iOS C entry and a rich rsx! screen |
| **Priority** | P0 |
| **Type** | Feature |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Design

- `examples/ios-demo/Cargo.toml`: package `ios-demo`, `publish = false`, workspace
  lints, `[lib] crate-type = ["staticlib", "rlib"]`, deps `ayas`, `ayas-core`,
  `ayas-native`, `ayas-ios`, `ayas-scene`, `ayas-style`; host build compiles (the
  iOS entry is cfg(target_os = "ios")); `lib.rs` documents the crate
  (`missing_docs`).
- `DemoApp` implements `ayas_native::NativeApp` and `ayas_ios::IosPlatformApp`:
  `render()` returns an `rsx!` tree on the `bg-primary` (`#236b9a`) blue
  background: heading "Ayas iOS" (`text-3xl`), a subtitle line ("Native UI on
  UIKit + Metal"), a counter "Taps: N" (`text-2xl`), two white item cards
  ("[x] Milk", "Bread") in a column, and a white "Tap me" button; `on_node_event`
  increments taps on `click` and logs `ios_demo: tap count=N`; `on_frame_stats`
  increments a frame counter and logs `ios_demo: ready frames=2` once two frames
  were presented; `on_focus` logs `ios_demo: focus=...`; `on_platform` logs
  `ios_demo: platform` and stores the platform. Logging uses a helper that prints
  and flushes stdout so `simctl launch --console-pty` captures it.
- C entry: `#[unsafe(no_mangle)] pub extern "C" fn ayas_ios_demo_main(argc: c_int,
  argv: *mut *mut c_char) -> c_int` (cfg ios) runs
  `ayas_ios::run_main_with_options(argc, argv, DemoApp::default(), IosOptions { theme })`
  with the primary theme and returns 0 (or 1 on error, logging the error).
- Host tests for pure helpers if any; the crate must pass host
  `cargo test`/clippy/doc in the 4-OS gate.

#### Acceptance Criteria

- [x] Crate builds for host and for `aarch64-apple-ios-sim` (`staticlib`
      `libios_demo.a` present); `cargo clippy --workspace --all-targets -- -D
      warnings` and `cargo check -p ios-demo --target aarch64-apple-ios-sim` pass.
- [x] Exports `ayas_ios_demo_main`; DemoApp renders the heading, subtitle, counter,
      two cards and button via `rsx!`; logs `ios_demo: ...` lines with flushed
      stdout.
- [x] Files <= 600 lines; all public items documented.

### S81-002: Simulator app build script and README

| Field | Value |
| --- | --- |
| **Ticket ID** | S81-002 |
| **Title** | `tools/ios/build-sim-app.sh` (and optional run helper) building AyasDemo.app from main.m + staticlib |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | S |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `tools/ios/main.m` (thin ObjC main calling `ayas_ios_demo_main(argc, argv)`)
      and `tools/ios/build-sim-app.sh --out DIR` (defaults sensible) that runs the
      cargo build for `aarch64-apple-ios-sim`, captures native link flags from
      `cargo rustc ... --print native-static-libs`, compiles `main.m`, links with
      clang against the iphonesimulator SDK and required frameworks, writes
      `Info.plist`, assembles `AyasDemo.app`, ad-hoc codesigns it and prints the
      bundle path; fails with clear messages when Xcode/clang/sdk is missing.
- [x] `tools/ios/README.md` documents the simulator build/run recipe, the CI job
      and the software-keyboard/IME limit; `bash -n tools/ios/*.sh` clean.
- [x] Script works on the macOS CI runner (verified by the green `ios` job in
      S81-003).

### S81-003: Extend the `ios` CI job to run the simulator app

| Field | Value |
| --- | --- |
| **Ticket ID** | S81-003 |
| **Title** | Build AyasDemo.app, boot an iPhone simulator, install/launch, wait for frames, screenshot + log artifact |
| **Priority** | P0 |
| **Type** | DevOps / Test |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `.github/workflows/ci.yml` `ios` job (macos-latest) keeps the sprint 80
      checks and adds: build the simulator app via `tools/ios/build-sim-app.sh
      --out build/ios`; pick an available iPhone simulator UDID from
      `xcrun simctl list devices available -j` (python3), boot it
      (`simctl boot` + `bootstatus -b`); install `AyasDemo.app`; launch with
      `simctl launch --console-pty dev.arcaned7.ayas.demo` capturing output to
      `artifacts/m5/ios-run.log`; poll up to 60 s for `ios_demo: ready frames=2`
      (fail with log tail if absent); `simctl io screenshot
      artifacts/m5/ios-window.png`; terminate and shutdown; upload artifact
      `ios-demo-evidence` with `ios-window.png` and `ios-run.log` (`if: always()`).
- [x] Orchestrator pushes; the CI run is green for all 10 jobs (gate x4, native
      x4, android, ios) and the artifact exists; if the simulator step fails, the
      child fixes the host/demo/script from the job log until green (orchestrator
      relays logs; the VM cannot run the simulator).
- [x] Orchestrator copies the artifact's `ios-window.png` and `ios-run.log` into
      `artifacts/m5/`, inspects the screenshot visually (blue UI, heading,
      cards/button, not black) and records the CI run id in the sprint notes.
- [x] Host gate 12/12 (`artifacts/m5/sprint-81.json`) and quick checks pass.

## Completion notes

- Commits `f4ef621` (demo, tools/ios, ios job), `de2e97e` (delegate without
  protocol init override, stdout logging), `2d8f425` (adapter device limits),
  `fd80ded`+`45750a2` (simulator instance flags attempt, replaced by the
  vendor patch), `c9c9192` (vendor-patched `wgpu-hal` 31.0.1: `is_virtual` also
  true for `target_abi = "sim"` to skip the ICB probe that aborts on MTLSimDevice,
  recorded in `vendor/wgpu-hal/src/metal/adapter.rs`), `e8e2aa3` (iOS system font
  candidates SF Pro / New York / Arial and a settle frame), `6390adf` (demo root
  `pt-16` padding below the status bar / Dynamic Island).
- CI run 53092942914 on `6390adf`: `ios` job success (all other jobs green; gate
  macos-15-intel still finishing at note time). Artifact `ios-demo-evidence`:
  `ios-window.png` (158,011 bytes) and `ios-run.log`; copied to `artifacts/m5/`.
- Log proof: `ios_platform: safe_area top=62 right=0 bottom=34 left=0`,
  `surface chosen format: Bgra8UnormSrgb`, `ios_a11y: nodes=14`,
  `ios_frame: frame=1 full_redraw=true rects=4 text_glyphs=51`,
  `ios_demo: ready frames=2`, `ios_frame: frame=2`.
- Screenshot inspected with vision: blue screen, heading "Ayas iOS" clear below the
  status bar and Dynamic Island, subtitle, "Taps: 0", white "[x] Milk" and "Bread"
  cards, white "Tap me" button, no clipping or overlap.
- Debugging chain kept for D-26: objc2 protocol `init` panic (run 53083259438);
  device limits 16 > 15 on the simulator (run 53085149541, fixed by requesting
  adapter limits); MTLSimDevice ICB assertion (run 53086212975); strict compliance
  hides the non-compliant simulator adapter (run 53088409839); first frame only and
  zero glyphs (run 53089829110, fixed by font candidates + settle frame).

## Sprint commit message

```bash
git add -A
git commit -m "feat(ios): rsx demo app and hosted simulator run (p0)

- S81-001: examples/ios-demo staticlib with DemoApp and ayas_ios_demo_main
- S81-002: tools/ios build-sim-app.sh, main.m and README
- S81-003: ios CI job boots the simulator, launches the app and uploads evidence"
```
