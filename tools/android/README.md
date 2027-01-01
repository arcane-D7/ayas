# Android host build and redroid smoke

Build the NativeActivity demo for Android arm64 with NDK r27c:

```sh
export ANDROID_NDK_HOME=/opt/data/android/android-ndk-r27c
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$PWD/tools/android/ndk-linker.sh"
cargo build -p android-demo --target aarch64-linux-android
ANDROID_MANIFEST=examples/android-demo/android/AndroidManifest.xml \
ANDROID_LIB=target/aarch64-linux-android/debug/libandroid_demo.so \
ANDROID_LIB_NAME=android_demo \
tools/android/build-apk.sh /opt/data/cache/scratch/android-demo.apk
```

GitHub Actions also runs an `android` job on `ubuntu-latest`. It uses the hosted
runner's `ANDROID_HOME=/usr/local/lib/android/sdk`, NDK r27c at
`ANDROID_NDK_HOME=/usr/local/lib/android/sdk/ndk/27.3.13750724`, build-tools
34.0.0, and platform android-34. The job installs the `aarch64-linux-android`
Rust target, runs Android-target clippy and build, packages and verifies the demo,
and uploads `target/android/ayas-demo-debug.apk` as the `android-demo-apk`
artifact. `ndk-linker.sh` selects `clang-18`, `clang-19`, or `clang` from the
NDK's `linux-x86_64` LLVM bin directory. Local APK signing resolves `KEYTOOL`
from the explicit environment value, `PATH`, or `$JAVA_HOME/bin/keytool`.

`build-apk.sh [OUT]` defaults to the `ayas-android` smoke library and manifest.
Override `ANDROID_MANIFEST`, `ANDROID_LIB`, and `ANDROID_LIB_NAME` to package a
specific NativeActivity. SDK tools can be local or bridged through the
`android-build` container (aapt2, zip, zipalign). Container packaging is signed
and verified on the host with `$ANDROID_JRE_HOME/bin/java` or
`/opt/data/android/jre/bin/java`, and `$APKSIGNER_JAR` or
`/opt/data/android/sdk-tools/apksigner.jar`. The default keystore is
`/opt/data/android/sdk-tools/debug.keystore`, overridable via
`ANDROID_DEBUG_KEYSTORE`. `ANDROID_HOME`/`ANDROID_SDK_ROOT` selects the local SDK;
the bridge uses `/work/sdk`. `ANDROID_NDK_HOME` and
`CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER` select the cross-build tools.

The app package defaults to `dev.arcaned7.ayas.spike` in `adb.sh`; override it
with `ANDROID_PACKAGE`. `ANDROID_ACTIVITY` defaults to
`android.app.NativeActivity`. `ANDROID_SERIAL` defaults to redroid15 at
`172.17.0.4:5555`.

```sh
tools/android/adb.sh clear
ANDROID_PACKAGE=dev.arcaned7.ayas.demo tools/android/adb.sh install /opt/data/cache/scratch/android-demo.apk
ANDROID_PACKAGE=dev.arcaned7.ayas.demo tools/android/adb.sh launch
tools/android/adb.sh screencap /opt/data/cache/scratch/android-demo.png
ANDROID_PACKAGE=dev.arcaned7.ayas.demo tools/android/adb.sh run-as cat files/state.json
tools/android/redroid-smoke.sh /opt/data/cache/scratch/android-demo.apk --out /opt/data/cache/scratch
```

The smoke script drives the demo twice, tests saved Milk/Bread items and a done
toggle, checks keyboard Back handling and reload, and writes screenshots and
filtered logs to the output directory. It clears app data between runs so both
runs exercise the same deterministic state. Redroid15 is Android 15 arm64-v8a
with software Vulkan and does not require KVM. Android-only dependencies remain
target-specific, so host tests do not require an Android runtime.
