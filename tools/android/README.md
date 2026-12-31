# Android spike build

Requires Rust 1.99, Android SDK platform 34/build-tools 34.0.0, JDK (`keytool`), NDK r27c, and adb. Set `ANDROID_HOME` and `ANDROID_NDK_HOME`. The debug keystore is generated outside the repo in `target/android/` on x86_64; in the VM bridge it is generated in `android-build:/work/out/ayas-apk/`.

On the Debian arm64 VM the NDK's Linux clang is x86_64, so `ndk-linker.sh` invokes it in an amd64 Ubuntu container under QEMU. The docker mount must be `/srv/hermes-vm/data:/opt/data` because `/opt/data` inside the Hermes container is not the Docker host's path. Build with:

```sh
export ANDROID_NDK_HOME=/opt/data/android/android-ndk-r27c
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$PWD/tools/android/ndk-linker.sh"
cargo check -p ayas-android --target aarch64-linux-android
cargo build -p ayas-android --target aarch64-linux-android
```

`build-apk.sh [OUT]` uses local tools only when aapt2, zipalign, apksigner, android.jar, keytool, and zip are usable on the current host (the x86_64 CI path). Otherwise it bridges to the running `android-build` container. The bridge stages the manifest and `libmain.so` under `/work/out/ayas-apk`, invokes the SDK tools and keytool there, signs/verifies, and copies the APK back:

```sh
docker exec android-build rm -rf /work/out/ayas-apk
docker exec android-build mkdir -p /work/out/ayas-apk/lib/arm64-v8a
tools/android/build-apk.sh /opt/data/cache/scratch/ayas-android-debug.apk
```

No Gradle is used. `tools/android/adb.sh` connects through `android-build` to redroid15 at 172.17.0.4:5555; the device is Android 15 arm64-v8a with software Vulkan and does not require KVM. Use its `install`, `launch`, `logcat`, and `screencap` subcommands.

Android-only crates: android-activity (MIT/Apache-2.0), android_logger (MIT/Apache-2.0), ndk (MIT/Apache-2.0), jni (MIT/Apache-2.0), raw-window-handle (MIT/Apache-2.0), wgpu (MIT/Apache-2.0), and log (MIT/Apache-2.0/MIT); no Android dependency is enabled on host builds.
