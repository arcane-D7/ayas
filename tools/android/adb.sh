#!/usr/bin/env bash
set -euo pipefail
ADB="${ADB:-}"
BRIDGED=0
if [[ -n "$ADB" ]]; then
  ADB=("$ADB")
else
  command -v docker >/dev/null || { echo "ADB unset and docker unavailable" >&2; exit 2; }
  BRIDGED=1
  ADB=(docker exec android-build /work/sdk/platform-tools/adb)
fi
DEVICE="${ANDROID_SERIAL:-172.17.0.4:5555}"
"${ADB[@]}" start-server >/dev/null
"${ADB[@]}" connect "$DEVICE" >/dev/null || true
case "${1:-}" in
  install) shift; if [[ "$BRIDGED" == 1 ]]; then docker cp "$1" android-build:/work/out/ayas-apk/install.apk; "${ADB[@]}" -s "$DEVICE" install -r /work/out/ayas-apk/install.apk; else "${ADB[@]}" -s "$DEVICE" install -r "$@"; fi ;;
  launch) "${ADB[@]}" -s "$DEVICE" shell am force-stop dev.arcaned7.ayas.spike; "${ADB[@]}" -s "$DEVICE" shell am start -n dev.arcaned7.ayas.spike/android.app.NativeActivity ;;
  logcat) shift; "${ADB[@]}" -s "$DEVICE" logcat "$@" ;;
  screencap) shift; if [[ "$BRIDGED" == 1 ]]; then "${ADB[@]}" -s "$DEVICE" shell screencap -p /sdcard/ayas-android-window.png; "${ADB[@]}" -s "$DEVICE" pull /sdcard/ayas-android-window.png /work/out/ayas-apk/ayas-android-window.png >/dev/null; docker cp android-build:/work/out/ayas-apk/ayas-android-window.png "$1"; else "${ADB[@]}" -s "$DEVICE" exec-out screencap -p > "${1:?output path required}"; fi ;;
  *) echo "usage: adb.sh install APK | launch | logcat [args] | screencap PATH" >&2; exit 2 ;;
esac
