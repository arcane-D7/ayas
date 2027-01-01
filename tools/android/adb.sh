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
  install)
    shift
    PACKAGE="${ANDROID_PACKAGE:-dev.arcaned7.ayas.spike}"
    if [[ "$BRIDGED" == 1 ]]; then
      docker cp "$1" android-build:/work/out/ayas-apk/install.apk
      APK_PATH=/work/out/ayas-apk/install.apk
    else
      APK_PATH="${1:?APK path required}"
    fi
  wait_for_package() {
    local attempt path
    for attempt in {1..10}; do
      path="$("${ADB[@]}" -s "$DEVICE" shell pm path "$PACKAGE" 2>/dev/null || true)"
      if [[ "$path" == *$'package:'* ]]; then
        printf '%s\n' "$path"
        return 0
      fi
      sleep 1
    done
    return 1
  }
  install_once() {
    set +e
    install_output="$("${ADB[@]}" -s "$DEVICE" install -r "$APK_PATH" 2>&1)"
    install_status=$?
    set -e
  }
  install_once
  if [[ "$install_output" == *Success* ]]; then
    if wait_for_package; then printf '%s\n' "$install_output"; else echo "install reported success but package path was not available" >&2; exit 1; fi
  elif [[ "$install_output" != *Failure* && "$install_status" -eq 0 ]]; then
    if wait_for_package; then
      echo "Success (package path verified after adb returned no text)"
    else
      echo "adb returned success with empty output, but package path did not appear" >&2
      exit 1
    fi
  else
    printf '%s\n' "$install_output" >&2
    "${ADB[@]}" -s "$DEVICE" uninstall "$PACKAGE" >/dev/null 2>&1 || true
    install_once
    if [[ "$install_output" == *Success* ]]; then
      if wait_for_package; then printf '%s\n' "$install_output"; else echo "retry reported success but package path was not available" >&2; exit 1; fi
    elif [[ "$install_status" -eq 0 ]] && [[ "$install_output" != *Failure* ]]; then
      if wait_for_package; then echo "Success (package path verified after adb returned no text on retry)"; else echo "retry returned success but package path did not appear" >&2; exit 1; fi
    else
      printf '%s\n' "$install_output" >&2
      echo "APK install failed after retry" >&2
      exit 1
    fi
  fi
    ;;

  launch) PACKAGE="${ANDROID_PACKAGE:-dev.arcaned7.ayas.spike}"; ACTIVITY="${ANDROID_ACTIVITY:-android.app.NativeActivity}"; "${ADB[@]}" -s "$DEVICE" shell am force-stop "$PACKAGE"; "${ADB[@]}" -s "$DEVICE" shell am start -n "$PACKAGE/$ACTIVITY" ;;
  run-as) shift; PACKAGE="${ANDROID_PACKAGE:-dev.arcaned7.ayas.spike}"; "${ADB[@]}" -s "$DEVICE" shell run-as "$PACKAGE" "$@" ;;
  input) shift; "${ADB[@]}" -s "$DEVICE" shell input "$@" ;;
  clear) "${ADB[@]}" -s "$DEVICE" logcat -c ;;
  logcat) shift; "${ADB[@]}" -s "$DEVICE" logcat "$@" ;;
  screencap) shift; if [[ "$BRIDGED" == 1 ]]; then "${ADB[@]}" -s "$DEVICE" shell screencap -p /sdcard/ayas-android-window.png; "${ADB[@]}" -s "$DEVICE" pull /sdcard/ayas-android-window.png /work/out/ayas-apk/ayas-android-window.png >/dev/null; docker cp android-build:/work/out/ayas-apk/ayas-android-window.png "$1"; else "${ADB[@]}" -s "$DEVICE" exec-out screencap -p > "${1:?output path required}"; fi ;;
  *) echo "usage: adb.sh install APK | launch | logcat [args] | screencap PATH" >&2; exit 2 ;;
esac
