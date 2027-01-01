# Sprint 79: P0 Android CI and M5 Android close

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Android CI and M5 Android close |
| **Sprint Goal** | Add a hosted CI `android` job that builds and uploads the demo APK with the runner SDK/NDK, record ADR D-25 for the Android host and toolchain limits, update CHANGELOG/README/PLAN, and confirm the full CI run (gate on 4 OS, native on 4 OS, android) is green on `main` |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | DevOps / Docs |
| **Primary Owner** | Hermes orchestrator (writer subagent batch) |
| **Source** | `sprint-planning/PLAN-M5.md` sprint 79 |
| **Depends On** | Sprints 73-78 |
| **Status** | ✅ Complete, commit 7a98b1c |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

- `cargo xtask ci --report artifacts/m5/sprint-79.json` (twelve gates)
- `.github/workflows/ci.yml` parses (python yaml) and a GitHub Actions run on the sprint commit is green for all jobs: `gate` x4, `native` x4, `android`
- Android demo APK built by the CI job and uploaded as artifact `android-demo-apk`

## Sprint Goal Statement

Sprints 73-78 delivered the Android host, text/IME, services and accessibility,
the demo APK and redroid evidence. The M5 Android half is not closed until a hosted
runner rebuilds the APK from a clean checkout (so the toolchain is not dependent on
this VM), the architecture and limits are recorded in an ADR, and the full CI matrix
(gate and native on Linux/Windows/macOS arm64/x64 plus the new android job) is green.
iOS (sprints 80-81) starts only after this.

## Environment context (verified 2027-01-01)

- Repo `/opt/data/workspace/ayas`, branch `main` at `912236d`. Read
  `sprint-planning/PLAN-M5.md`, this file, `docs/dev-charter.md`,
  `.github/workflows/ci.yml`, `tools/android/{build-apk.sh,ndk-linker.sh,adb.sh,README.md}`,
  `examples/android-demo/`, `crates/ayas-android/` and `docs/decisions.md` (D-24 is
  the latest entry; D-25 is reserved for this sprint).
- GitHub-hosted `ubuntu-latest` is Ubuntu 24.04 with preinstalled Android SDK at
  `/usr/local/lib/android/sdk` (`ANDROID_HOME`), `ANDROID_NDK_HOME=/usr/local/lib/android/sdk/ndk/27.3.13750724`
  (r27c, linux-x86_64 clang-18), build-tools 34.0.0 (aapt2, zipalign, apksigner),
  platform `android-34`, JDK (`keytool`), `zip`. The repo is public; standard
  runners are free. Existing `gate` job installs the Rust toolchain with `rustup
  toolchain install --profile minimal --component rustfmt --component clippy` and
  `rustup target add wasm32-unknown-unknown`; the `android` job should do the same
  plus `rustup target add aarch64-linux-android`.
- `tools/android/ndk-linker.sh` currently expects `$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/clang-18`
  and runs it directly on x86_64 hosts, via Docker on this arm64 VM. `build-apk.sh`
  direct path requires executable aapt2/zipalign/apksigner, android.jar, `keytool`
  on PATH and `zip`; defaults keep the smoke manifest/lib. It uses
  `SDK=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-/work/sdk}}`. On runners `keytool` may be
  under `$JAVA_HOME/bin` instead of PATH: make the script resolve `KEYTOOL` from
  `KEYTOOL` env, PATH or `$JAVA_HOME/bin/keytool`. Consider a clang fallback
  (`clang-18`, `clang-19`, `clang`) in `ndk-linker.sh` and an explicit error if the
  NDK or SDK tools are missing.
- `examples/android-demo` is a workspace member, so the existing 4-OS `gate` job now
  also builds/tests/docs it on Linux, Windows and macOS; check `cargo doc` and clippy
  pass for it on those hosts (host cfg has android code disabled). `cargo xtask ci`
  passed locally on Linux in sprint 78.
- Push rights: orchestrator pushes to `main` and inspects runs with the GitHub API
  (`curl -s "https://api.github.com/repos/arcane-D7/ayas/actions/runs?per_page=1"`,
  `/runs/<id>/jobs`, `/actions/jobs/<jid>/logs`), authenticating with
  `git credential fill` (never print the token).

## Tickets

### S79-001: Hosted `android` CI job and script robustness

| Field | Value |
| --- | --- |
| **Ticket ID** | S79-001 |
| **Title** | Add `android` job to `.github/workflows/ci.yml` building, verifying and uploading the demo APK on ubuntu-latest |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Design

- Add a third job `android` (independent of the matrices) with `permissions:
  contents: read`, `runs-on: ubuntu-latest`:
  - `actions/checkout@v4`;
  - Rust toolchain from `rust-toolchain.toml` (same pattern as `gate`), then
    `rustup target add aarch64-linux-android`;
  - build step with env `ANDROID_MANIFEST=examples/android-demo/android/AndroidManifest.xml`,
    `ANDROID_LIB=target/aarch64-linux-android/debug/libandroid_demo.so`,
    `ANDROID_LIB_NAME=android_demo`,
    `CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$PWD/tools/android/ndk-linker.sh`:
    `cargo clippy -p android-demo --target aarch64-linux-android -- -D warnings`,
    `cargo build -p android-demo --target aarch64-linux-android`,
    `tools/android/build-apk.sh target/android/ayas-demo-debug.apk`,
    `apksigner verify --verbose` (path from `$ANDROID_HOME/build-tools/34.0.0/apksigner`),
    print APK size and `sha256sum`;
  - upload artifact `android-demo-apk` with `if-no-files-found: error`
    (`actions/upload-artifact@v4`, same version the gate job uses for reports).
- Make `tools/android/ndk-linker.sh` and `build-apk.sh` work on the runner without
  edits beyond env: clang candidate resolution, keytool resolution
  (`KEYTOOL`/PATH/`$JAVA_HOME/bin/keytool`), fail with clear messages when SDK/NDK
  parts are missing. Keep the VM container bridge and host-JRE signing path intact
  (the bridge triggers only when local SDK tools are not executable on the host).
- Update `tools/android/README.md` with the CI job, artifact name and the runner
  env assumptions.

#### Acceptance Criteria

- [x] `.github/workflows/ci.yml` has jobs `gate`, `native`, `android`; YAML parses
      (`python3 -c 'import yaml; yaml.safe_load(open(...))'`); gate/native matrices
      unchanged; `bash -n` clean for the scripts.
- [x] Local quick checks pass (host tests, Android-target clippy for android-demo,
      `cargo xtask ci --quick`, `cargo deny check`).
- [x] After the orchestrator pushes, the GitHub Actions run on the sprint commit is
      green for all 9 jobs (gate x4, native x4, android) and the `android` job log
      shows the clippy, build, packaging, `apksigner verify` and upload steps with
      the artifact listed (`android-demo-apk`). If the android job fails, the child
      fixes the workflow/scripts from the job log until green (orchestrator relays
      logs).

### S79-002: ADR D-25, CHANGELOG and PLAN updates (orchestrator)

| Field | Value |
| --- | --- |
| **Ticket ID** | S79-002 |
| **Title** | Record the Android host and toolchain decisions and close the Android plan rows |
| **Priority** | P0 |
| **Type** | Docs |
| **Estimated Effort** | S |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `docs/decisions.md` D-25 "Android host, toolchain and runtime limits
      (2026-01-01)": `android-activity 0.6.2` NativeActivity backend (no
      game-activity, so `window_insets()` is unavailable and insets come from JNI),
      wgpu Vulkan via SwiftShader on redroid15, `ayas-native` sharing and
      `DisplayList::scaled` physical rendering, `jni 0.21` for platform services and
      `accesskit_android 0.10` with `embedded-dex` (its own jni 0.22), Gradle-free
      APK packaging (aapt2/zipalign in the android-build container on the arm64 VM,
      host arm64 JRE for apksigner; direct path on x86_64 CI), hosted `android` CI
      job building the APK only (no KVM, runtime proof on redroid15), limits
      (software Vulkan only, open_url needs an activity handler, smoke services
      counter resets on relaunch, text field value stored as node text and hit_test
      fix, IME text vs hardware keys, no emulator in CI, no hardware device run).
- [x] `CHANGELOG.md` Unreleased gains the M5 Android entries (ayas-native,
      ayas-android host/IME/platform/a11y, tools/android, android-demo, CI android
      job, shared fixes: DisplayList::scaled, hit_test input fields, MCP body drain
      if not already listed; check what M4 entries look like and follow the format).
- [x] `README.md` status and limits reflect the android CI job; `sprint-planning/PLAN-M5.md`
      header updated (Android half complete, iOS next) and rows 73-79 marked complete.

### S79-003: Final gate and CI confirmation

| Field | Value |
| --- | --- |
| **Ticket ID** | S79-003 |
| **Title** | 12-gate report, green GitHub Actions run on the sprint commit, push |
| **Priority** | P0 |
| **Type** | Test |
| **Estimated Effort** | S |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m5/sprint-79.json` passes 12/12.
- [x] Sprint commit and docs commit pushed to `main`; the CI run for the final
      commit is green for all 9 jobs; the orchestrator records the run id, commit
      and job outcomes in the sprint notes and the plan.
- [x] No open blocker for M5 iOS (sprints 80-82) beyond the documented "needs a
      macOS runner" constraint.

## Completion notes

- Commit `7a98b1c`, gate report `artifacts/m5/sprint-79.json` (12/12 PASS).
- CI job `android` (ubuntu-latest): rustup target aarch64-linux-android, Android-target
  clippy for android-demo, cargo build, tools/android/build-apk.sh on the direct
  x86_64 SDK 34 / NDK r27c path, apksigner verify, APK size and sha256 printed,
  artifact `android-demo-apk` uploaded. Job id 164346725221 completed success in
  about 2 minutes; APK 52,138,432 bytes, v2 and v3 signatures verified, uploaded
  artifact zip 11,259,236 bytes (artifact id 18374374931).
- Scripts hardened for the runner: ndk-linker.sh resolves clang-18/19/clang with
  clear errors; build-apk.sh resolves KEYTOOL from env/PATH/JAVA_HOME and checks
  zip and SDK files; container bridge and host-JRE signing unchanged.
- Run 53073647332 on 7a98b1c completed success at 2027-01-01T02:20:18Z: 9/9 jobs
  green (android, gate linux/Windows/macOS arm64/macOS x64, native same four).
- D-25, CHANGELOG M5 Android entry, README CI note and PLAN-M5 rows/header updated
  in the docs commit.

## Sprint commit message

```bash
git add -A
git commit -m "ci(android): build and upload the demo APK on a hosted runner (p0)

- S79-001: android CI job, script robustness for runner SDK/NDK and keytool
- S79-002: ADR D-25, CHANGELOG and PLAN updates for the Android half of M5
- S79-003: final gate report and green CI run"
```
