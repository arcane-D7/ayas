# ayas-android

Thin Android NativeActivity adapter spike. Android targets build a `libmain.so` with wgpu; host targets expose only density conversion helpers and their tests. Android dependencies are target-gated. Build with `tools/android/ndk-linker.sh` as described in `tools/android/README.md`.
