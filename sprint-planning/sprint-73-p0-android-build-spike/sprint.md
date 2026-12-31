# Sprint 73: P0 Android build spike

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Android build spike |
| **Sprint Goal** | Prove the Android toolchain end to end: `crates/ayas-android` compiles as a NativeActivity cdylib, a signed debug APK is built without Gradle through `tools/android/`, and a minimal wgpu Vulkan frame is presented on the redroid15 container |
| **Duration Estimate** | ~1.5 days |
| **Priority** | P0 |
| **Sprint Type** | Architecture / DevOps |
| **Primary Owner** | Hermes orchestrator (writer subagent batch) |
| **Source** | `sprint-planning/PLAN-M5.md` (PRD section 12 M5, section 7.9 FR-P3) |
| **Depends On** | Sprints 01-72 (M4.1 close) |
| **Status** | ✅ Complete, commit 5408a68 |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

Every ticket must pass its acceptance criteria AND the full health check suite before the sprint commit is made.

## Health Check Commands

- `cargo xtask ci --report artifacts/m5/sprint-73.json` (twelve gates; the host gate
  compiles and tests the new crate with cfg-gated Android code)
- `cargo check -p ayas-android --target aarch64-linux-android`
- `tools/android/build-apk.sh` produces the debug APK
- redroid15 run: install, launch, logcat shows `frames_rendered=2 status=presented`,
  screenshot saved to `artifacts/m5/android-window.png`

## Sprint Goal Statement

M4 closed the native scene/gpu/desktop stack on desktop OSes. M5 starts the mobile
adapters. Before writing the real Android host, the riskiest unknowns must be retired
with real evidence: can this arm64 VM build an Android cdylib with the pinned Rust
1.99.0 toolchain and an NDK; can an APK be assembled without Gradle from the SDK that
already exists in the `android-build` container; and does redroid15 (`ro.hardware.vulkan
= pastel`, software rendering) give wgpu a working Vulkan surface.

This sprint delivers only the spike: a crate skeleton with host-testable helpers, a
minimal `android_main` that creates the wgpu surface on the native window and presents
two frames of a small Ayas scene, the build/run scripts, and the first screenshot.

## Environment context (verified 2026-12-31)

- Host: Debian 13 trixie, aarch64, no sudo, rustup toolchain 1.99.0 with the
  `aarch64-linux-android` target installed (`rustup target list --installed`).
- Docker container `android-build` (ubuntu:24.04, x86_64 under qemu binfmt, running):
  has `/work/sdk` with `platforms/android-34`, `build-tools/34.0.0` (aapt2, d8,
  zipalign, apksigner), `platform-tools/adb`, `cmdline-tools`, and a JDK (`java`).
  There is no Rust toolchain and no NDK inside it. `adb` is not in PATH; call
  `/work/sdk/platform-tools/adb`.
- Docker container `redroid15` (android 15, arm64-v8a, bridge IP 172.17.0.4, port
  5555 published on 127.0.0.1:5555): `ro.hardware.vulkan=pastel`,
  `/vendor/lib64/hw/vulkan.pastel.so` present, `ro.hardware.egl=angle`,
  `ro.boot.redroid_gpu_mode=guest`, display 720x1280 at 320 dpi.
  `docker exec android-build sh -c '/work/sdk/platform-tools/adb start-server;
  /work/sdk/platform-tools/adb connect 172.17.0.4:5555; adb devices'` lists the device.
- No Android NDK on the host. `https://dl.google.com/android/repository/android-ndk-r27c-linux.zip`
  answers HTTP 200 (~700 MB); the NDK linux prebuilt clang is an x86_64 binary, and
  the host has no x86_64 loader (`/lib64/ld-linux-x86-64.so.2` is absent), so the NDK
  clang cannot execute directly on the host. Bind mounts of `/opt/data` into
  `docker run` work, and `android-build` (x86_64) runs NDK clang natively when the NDK
  and the build files are mounted into it.
- Crate facts (crates.io, 2026-12-31): `android-activity 0.6.2` (already in
  Cargo.lock; use `default-features = false, features = ["native-activity"]` so the
  game-activity C++ glue and its C compiler are not needed), `ndk 0.9.0`,
  `jni 0.22.5`, `accesskit_android 0.10.0`. `ndk::native_window::NativeWindow`
  implements `raw_window_handle` 0.6 `HasWindowHandle`, `Send` and `Sync` (no
  `HasDisplayHandle` impl was found), and `android-activity`'s `AndroidApp::native_window()`
  returns that `NativeWindow`. Entry point required by android-activity:
  `#[unsafe(no_mangle)] fn android_main(app: android_activity::AndroidApp)`; the
  cdylib must be `libmain.so` for a manifest whose NativeActivity meta-data sets
  `android.app.lib_name=main`.
- `ayas-gpu::SurfaceContext::new` takes `Arc<W>` where
  `W: HasWindowHandle + HasDisplayHandle + Send + Sync + 'static`. If the NDK window
  lacks the display handle trait, add a small wrapper newtype in `ayas-android` that
  implements both raw-window-handle 0.6 traits (`AndroidNdkWindowHandle` plus the
  Android display handle) around `Arc<NativeWindow>`.
- Workspace gate rules: 12 gates, 600-line files, `#![deny(missing_docs)]`,
  workspace lints `unsafe_code = "deny"` (local `#[allow(unsafe_code)]` with SAFETY
  comments is the pattern for adapters), no em/en dash, English only. The `DEPS` gate
  already maps `ayas-android` to layer 3; Android-only dependencies go under
  `[target.'cfg(target_os = "android")'.dependencies]` so host builds and tests keep
  working. Existing desktop tests and templates must stay green.

## Tickets

### S73-001: Android toolchain and APK packaging scripts

| Field | Value |
| --- | --- |
| **Ticket ID** | S73-001 |
| **Title** | `tools/android/` NDK linker wrapper, APK build script without Gradle, redroid adb helper, README |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | M |
| **Source Finding** | PLAN-M5 sprint 73, toolchain risk |
| **Status** | 🔄 Planned |

#### Context

No Gradle project exists and the VM cannot run x86_64 NDK clang directly. The
Kelor repo (`/opt/data/workspace/Jurupari/apps/android/build.sh`) shows the
no-Gradle APK recipe used on this VM: `aapt2 link` a manifest against
`android-34/android.jar`, add `classes*.dex` (not needed for a pure NativeActivity
app when `<application android:hasCode="false">`), zip native libraries at
`lib/arm64-v8a/libmain.so`, `zipalign -f 4`, then `apksigner sign` with a debug
keystore. The same SDK lives in the `android-build` container at `/work/sdk`.

#### Acceptance Criteria

- [x] `tools/android/README.md` documents prerequisites (`ANDROID_HOME` with
      platform android-34 and build-tools 34.0.0, JDK for apksigner/keytool, NDK r27c
      under `ANDROID_NDK_HOME`, adb), the VM wrapper path, the CI path, and the
      redroid15 container details (no KVM, adb through `android-build`, IP
      172.17.0.4:5555).
- [x] `tools/android/ndk-linker.sh` (or equivalent) runs the NDK clang link step so
      `cargo build -p ayas-android --target aarch64-linux-android` works on this
      arm64 VM (docker wrapper around the x86_64 NDK clang with `/opt/data` and the
      scratch dir mounted, same container pattern as `android-build`), and works
      natively on x86_64 CI without Docker when `ANDROID_NDK_HOME` is set.
- [x] `tools/android/build-apk.sh` builds a debug-signed APK from a manifest and the
      compiled `libmain.so`: `aapt2 link`, zip `lib/arm64-v8a/libmain.so`, align,
      sign with an auto-generated debug keystore outside the repo (e.g. under
      `target/android/` or `$HOME`), verify with `apksigner verify`, print the APK
      path and size. It accepts `ANDROID_HOME`, `ANDROID_NDK_HOME`, package name and
      output path via env or args, never commits a keystore, and has no Gradle
      dependency.
- [x] `tools/android/adb.sh` wraps adb through the `android-build` container (connect
      to the redroid bridge IP when needed, run a command, `install`, `logcat`,
      `screencap` to a host path) and is used by the run/smoke scripts.
- [x] Both scripts are executable (`chmod +x`), `bash -n` clean, and documented in
      the sprint notes with the exact commands run.

### S73-002: `ayas-android` crate and minimal NativeActivity host

| Field | Value |
| --- | --- |
| **Ticket ID** | S73-002 |
| **Title** | New L3 crate with android-activity NativeActivity entry, wgpu Vulkan surface and a two-frame Ayas scene |
| **Priority** | P0 |
| **Type** | Feature / Architecture |
| **Estimated Effort** | M |
| **Source Finding** | PLAN-M5 sprint 73, PRD section 7.9 |
| **Status** | 🔄 Planned |

#### Context

`crates/ayas-android/Cargo.toml` joins the workspace (members are `crates/*`, so no
root edit is needed). It is the thin Android adapter (layer 3): it depends on
`ayas-platform` L0, `ayas-scene`/`ayas-gpu` L1 and, under
`[target.'cfg(target_os = "android")'.dependencies]`, on `android-activity`,
`ndk`, `jni` and `wgpu` (for the raw surface wrapper if needed). Host builds must
compile with cfg-gated android code and host tests for pure helpers (density/scale
conversion, pointer mapping placeholders).

The minimal host must: declare `#[no_mangle]`/`#[unsafe(no_mangle)] android_main(app)`
behind `#[cfg(target_os = "android")]`; poll events with `app.poll_events`; on
`MainEvent::InitWindow` take `app.native_window()`, create a wgpu surface through
`ayas_gpu::SurfaceContext::new`, build a `Renderer::with_format`, lay out a small
`Node` tree with `ayas_scene`/`ayas_style` (a heading text such as "Ayas Android" on
a coloured background), render and present two frames, then log
`android_smoke: frames_rendered=2 status=presented` and stay alive until
`MainEvent::Destroy` (NativeActivity requires the loop to keep polling; do not call
`std::process::exit`). Logging must be visible in `adb logcat` (e.g. `android_logger`
crate or NDK log; pick an allowlisted licence dependency and document it).

The Android manifest lives under `crates/ayas-android/android/AndroidManifest.xml`
(package `dev.arcaned7.ayas.spike`, a NativeActivity exported activity with meta-data
`android.app.lib_name=main`, `android:hasCode="false"`, orientation/sensor config like
the Kelor manifest, label "Ayas Android"). `crate-type = ["cdylib"]` on Android; keep
a `lib` target for host tests.

#### Acceptance Criteria

- [x] `crates/ayas-android` exists with `Cargo.toml`, `src/lib.rs` (module docs,
      `#![deny(missing_docs)]`), pure host-testable helper module(s) with unit tests,
      and the cfg-gated Android host module; no file over 600 lines.
- [x] `cargo check -p ayas-android --target aarch64-linux-android` passes with the
      NDK linker wrapper (or `cargo build -p ayas-android --target
      aarch64-linux-android` produces `target/aarch64-linux-android/debug/libayas_android.so`).
- [x] The APK is built with `tools/android/build-apk.sh` from the manifest and a
      `libmain.so` copy of the built cdylib, signed and `apksigner verify` clean;
      `libmain.so` and the manifest are the only payload.
- [x] The Android code uses `ndk 0.9` / `android-activity 0.6.2` (`native-activity`
      feature) / `jni 0.22` and raw-window-handle 0.6; unsafe blocks are local and
      carry SAFETY comments; Cargo.lock is updated; `cargo deny check` stays green.
- [x] Host `cargo test -p ayas-android`, `cargo clippy --workspace --all-targets -- -D
      warnings` and `cargo clippy -p ayas-android --target aarch64-linux-android -- -D
      warnings` pass.

### S73-003: Redroid verification and spike evidence

| Field | Value |
| --- | --- |
| **Ticket ID** | S73-003 |
| **Title** | Install and launch the spike APK on redroid15, prove two presented frames, capture the screenshot |
| **Priority** | P0 |
| **Type** | Test / Evidence |
| **Estimated Effort** | S |
| **Source Finding** | PLAN-M5 sprint 73, runtime risk (software Vulkan) |
| **Status** | 🔄 Planned |

#### Context

redroid15 runs Android 15 arm64-v8a with software Vulkan (`pastel`). The adapter line
and the two-frame line must be read from `adb logcat` after `am start`. The screenshot
is captured with `adb exec-out screencap -p > artifacts/m5/android-window.png` (host
side) and inspected by the orchestrator with vision analysis. A black or empty screen
is a failure even if logcat says presented.

#### Acceptance Criteria

- [x] The APK installs (`adb install -r`) and launches on redroid15 (component
      `dev.arcaned7.ayas.spike/android.app.NativeActivity`); `adb logcat -d` shows the
      adapter line (Pastel/llvmpipe/Vulkan or whatever wgpu selects) and
      `android_smoke: frames_rendered=2 status=presented` with no panic or crash.
- [x] `artifacts/m5/android-window.png` is committed from a real `screencap` and shows
      the rendered scene (coloured background plus readable text), not a blank frame.
- [x] A second install-and-launch run reproduces the same output (no flakiness).
- [x] `tools/android/adb.sh` is used for the run; the exact commands and log lines are
      recorded in the sprint notes.
- [x] `cargo xtask ci --report artifacts/m5/sprint-73.json` passes 12/12 on the host
      (orchestrator runs it before the commit).

## Completion notes

- Commit `5408a68`, gate report `artifacts/m5/sprint-73.json` (12/12 PASS).
- Toolchain: NDK r27c unpacked at `/opt/data/android/android-ndk-r27c` (outside the
  repo); `tools/android/ndk-linker.sh` runs NDK clang through `ubuntu:24.04` under
  QEMU with `/srv/hermes-vm/data:/opt/data`, and directly on x86_64 hosts.
- APK: `/opt/data/cache/scratch/ayas-android-debug.apk`, 47,600,056 bytes,
  `apksigner verify` v2/v3 ok. Packaging runs in `android-build` via `docker cp`,
  `aapt2 link`, zip, `zipalign`, `keytool`, `apksigner` (slow under QEMU; the
  direct x86_64 path is reserved for CI).
- Run 1 and run 2 on redroid15 both logged:
  `android_adapter: name=SwiftShader Device (LLVM 16.0.0) backend=Vulkan device_type=Cpu`,
  `android_scene: font_catalog_entries=3`,
  `android_smoke: frames_rendered=2 status=presented` (excerpts in
  `artifacts/m5/android-run1-excerpt.log` and `android-run2-excerpt.log`).
- Screenshot `artifacts/m5/android-window.png` (720x1280, 19,797 bytes): blue scene
  with readable white "Ayas Android" text, visually verified.
- Android font discovery added to `ayas-scene` (`/system/fonts` Roboto and
  Droid Sans candidates); 350 lines.

## Sprint commit message

```bash
git add -A
git commit -m "feat(android): spike the NativeActivity host and APK build (p0)

- S73-001: tools/android NDK linker wrapper, Gradle-free APK build and redroid adb helper
- S73-002: ayas-android crate with android-activity, wgpu surface and two-frame scene
- S73-003: redroid15 run evidence and screenshot"
```
