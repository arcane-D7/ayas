#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SDK="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-/work/sdk}}"
OUT="${1:-${ANDROID_APK_OUT:-$ROOT/target/android/ayas-android-debug.apk}}"
LIB="${ANDROID_LIB:-$ROOT/target/aarch64-linux-android/debug/libayas_android.so}"
MANIFEST="${ANDROID_MANIFEST:-$ROOT/crates/ayas-android/android/AndroidManifest.xml}"
LIB_NAME="${ANDROID_LIB_NAME:-main}"
[[ -f "$LIB" ]] || { echo "missing $LIB; build the selected Android library first" >&2; exit 2; }
[[ -f "$MANIFEST" ]] || { echo "missing Android manifest: $MANIFEST" >&2; exit 2; }
[[ "$LIB_NAME" =~ ^[A-Za-z0-9_-]+$ ]] || { echo "invalid ANDROID_LIB_NAME: $LIB_NAME" >&2; exit 2; }
mkdir -p "$(dirname "$OUT")"
AAPT="$SDK/build-tools/34.0.0/aapt2"
ZIPALIGN="$SDK/build-tools/34.0.0/zipalign"
SIGNER="$SDK/build-tools/34.0.0/apksigner"
JAR="$SDK/platforms/android-34/android.jar"
if [[ -f "$AAPT" && -f "$ZIPALIGN" && -f "$SIGNER" && -f "$JAR" && -x "$AAPT" && -x "$ZIPALIGN" && -x "$SIGNER" ]]; then
  KEYTOOL="${KEYTOOL:-}"
  if [[ -n "$KEYTOOL" ]]; then
    if [[ ! -x "$KEYTOOL" ]]; then
      KEYTOOL_PATH="$(command -v "$KEYTOOL" 2>/dev/null || true)"
      if [[ -n "$KEYTOOL_PATH" ]]; then KEYTOOL="$KEYTOOL_PATH"; fi
    fi
  elif command -v keytool >/dev/null 2>&1; then
    KEYTOOL="$(command -v keytool)"
  elif [[ -n "${JAVA_HOME:-}" && -x "$JAVA_HOME/bin/keytool" ]]; then
    KEYTOOL="$JAVA_HOME/bin/keytool"
  else
    echo "keytool not found; set KEYTOOL, add it to PATH, or set JAVA_HOME" >&2
    exit 2
  fi
  if [[ ! -x "$KEYTOOL" ]]; then
    echo "KEYTOOL is not executable or not found on PATH: $KEYTOOL" >&2
    exit 2
  fi
  if ! command -v zip >/dev/null 2>&1; then
    echo "zip is required to package the Android APK" >&2
    exit 2
  fi
  STAGE="$ROOT/target/android/apk-stage"
  mkdir -p "$STAGE/lib/arm64-v8a"
  cp "$MANIFEST" "$STAGE/AndroidManifest.xml"
  cp "$LIB" "$STAGE/lib/arm64-v8a/lib$LIB_NAME.so"
  if [[ ! -f "$ROOT/target/android/debug.keystore" ]]; then
    "$KEYTOOL" -genkeypair -keystore "$ROOT/target/android/debug.keystore" -storepass android -keypass android -alias androiddebugkey -dname 'CN=Android Debug,O=Android,C=US' -keyalg RSA -keysize 2048 -validity 10000 >/dev/null 2>&1
  fi
  "$AAPT" link -o "$STAGE/base.apk" -I "$JAR" --manifest "$STAGE/AndroidManifest.xml" --version-code 1 --version-name 0.1.0
  (cd "$STAGE" && zip -q -0 base.apk "lib/arm64-v8a/lib$LIB_NAME.so")
  "$ZIPALIGN" -f 4 "$STAGE/base.apk" "$OUT.aligned"
  "$SIGNER" sign --ks "$ROOT/target/android/debug.keystore" --ks-pass pass:android --key-pass pass:android --out "$OUT" "$OUT.aligned"
  "$SIGNER" verify --verbose "$OUT"
else
  command -v docker >/dev/null 2>&1 || { echo "Android SDK build-tools 34.0.0 or platform android-34 are missing/non-executable under $SDK, and docker is unavailable for the container bridge" >&2; exit 2; }
  docker exec android-build rm -rf /work/out/ayas-apk
  docker exec android-build mkdir -p "/work/out/ayas-apk/lib/arm64-v8a"
  docker cp "$MANIFEST" android-build:/work/out/ayas-apk/AndroidManifest.xml
  docker cp "$LIB" "android-build:/work/out/ayas-apk/lib/arm64-v8a/lib$LIB_NAME.so"
  docker exec android-build sh -c 'rm -f /work/out/ayas-apk/rc /work/out/ayas-apk/build.log'
  docker exec -d android-build sh -c "cd /work/out/ayas-apk; { set -e; KEYTOOL=\"\$(command -v keytool || printf /usr/bin/keytool)\"; \"\$KEYTOOL\" -genkeypair -keystore debug.keystore -storepass android -keypass android -alias androiddebugkey -dname \"CN=Android Debug,O=Android,C=US\" -keyalg RSA -keysize 2048 -validity 10000 >/dev/null 2>&1; /work/sdk/build-tools/34.0.0/aapt2 link -o base.apk -I /work/sdk/platforms/android-34/android.jar --manifest AndroidManifest.xml --version-code 1 --version-name 0.1.0; zip -q -0 base.apk lib/arm64-v8a/lib$LIB_NAME.so; /work/sdk/build-tools/34.0.0/zipalign -f 4 base.apk aligned.apk; } >build.log 2>&1; echo \$? >rc"
  for _ in {1..1800}; do
    if docker exec android-build test -f /work/out/ayas-apk/rc; then break; fi
    sleep 1
  done
  if ! docker exec android-build test -f /work/out/ayas-apk/rc; then echo "APK container build timed out; inspect android-build:/work/out/ayas-apk/build.log" >&2; exit 1; fi
  BUILD_RC="$(docker exec android-build cat /work/out/ayas-apk/rc)"
  docker exec android-build cat /work/out/ayas-apk/build.log
  [[ "$BUILD_RC" == 0 ]] || { echo "APK container build failed with status $BUILD_RC" >&2; exit "$BUILD_RC"; }
  docker cp android-build:/work/out/ayas-apk/aligned.apk "$OUT.aligned"
  HOST_JAVA="${ANDROID_JRE_HOME:-/opt/data/android/jre}/bin/java"
  HOST_KEYTOOL="${ANDROID_JRE_HOME:-/opt/data/android/jre}/bin/keytool"
  HOST_SIGNER="${APKSIGNER_JAR:-/opt/data/android/sdk-tools/apksigner.jar}"
  KEYSTORE="${ANDROID_DEBUG_KEYSTORE:-/opt/data/android/sdk-tools/debug.keystore}"
  if [[ -x "$HOST_JAVA" && -f "$HOST_SIGNER" ]]; then
    if [[ ! -f "$KEYSTORE" ]]; then
      mkdir -p "$(dirname "$KEYSTORE")"
      "$HOST_KEYTOOL" -genkeypair -keystore "$KEYSTORE" -storepass android -keypass android -alias androiddebugkey -dname 'CN=Android Debug,O=Android,C=US' -keyalg RSA -keysize 2048 -validity 10000 >/dev/null 2>&1
    fi
    "$HOST_JAVA" -jar "$HOST_SIGNER" sign --ks "$KEYSTORE" --ks-pass pass:android --key-pass pass:android --out "$OUT" "$OUT.aligned"
    "$HOST_JAVA" -jar "$HOST_SIGNER" verify --verbose "$OUT"
  else
    docker cp "$OUT.aligned" android-build:/work/out/ayas-apk/aligned.apk
    docker exec android-build /work/sdk/build-tools/34.0.0/apksigner sign --ks /work/out/ayas-apk/debug.keystore --ks-pass pass:android --key-pass pass:android --out /work/out/ayas-apk/signed.apk /work/out/ayas-apk/aligned.apk
    docker exec android-build /work/sdk/build-tools/34.0.0/apksigner verify --verbose /work/out/ayas-apk/signed.apk
    docker cp android-build:/work/out/ayas-apk/signed.apk "$OUT"
  fi
fi
printf 'APK: %s (%s bytes)\n' "$OUT" "$(stat -c %s "$OUT")"
