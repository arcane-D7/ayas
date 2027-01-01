# Android host build and redroid smoke

The VM uses NDK r27c and a NativeActivity APK. Build the smoke feature with:

```sh
export ANDROID_NDK_HOME=/opt/data/android/android-ndk-r27c
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$PWD/tools/android/ndk-linker.sh"
cargo build -p ayas-android --features smoke --target aarch64-linux-android
```

`build-apk.sh [OUT]` uses local Android SDK tools when available (the x86_64 CI
path). Otherwise it bridges aapt2, zip, and zipalign through `android-build`.
The bridge signs and verifies on the host when Java is available at
`$ANDROID_JRE_HOME/bin/java` or `/opt/data/android/jre/bin/java`, with signer
`$APKSIGNER_JAR` or `/opt/data/android/sdk-tools/apksigner.jar`. The default
keystore is `/opt/data/android/sdk-tools/debug.keystore`; override it with
`ANDROID_DEBUG_KEYSTORE`. If host signing tools are absent, it falls back to
container apksigner. Keys stay outside the repository.

```sh
tools/android/build-apk.sh /opt/data/cache/scratch/ayas-android-debug.apk
tools/android/adb.sh clear
tools/android/adb.sh install /opt/data/cache/scratch/ayas-android-debug.apk
tools/android/adb.sh launch
tools/android/adb.sh screencap /opt/data/cache/scratch/android-host-before.png
tools/android/adb.sh logcat -d
```

The `install` command checks for adb's `Success` result; if an update fails (for
example, an APK signature mismatch), it uninstalls `dev.arcaned7.ayas.spike` and
retries once. Override the package with `ANDROID_PACKAGE`. `adb.sh` connects to
redroid15 at 172.17.0.4:5555 by default; override with `ANDROID_SERIAL`. The
runtime is Android 15 arm64-v8a with software Vulkan and does not require KVM.

Android-only dependencies remain behind target-specific dependencies; host tests
and checks work without an Android runtime.

