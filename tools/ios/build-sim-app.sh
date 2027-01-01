#!/usr/bin/env bash
set -euo pipefail

usage() {
  echo "Usage: $0 [--out DIR]" >&2
}
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
OUT="$ROOT/build/ios"
while (($#)); do
  case "$1" in
    --out)
      (($# >= 2)) || { usage; exit 2; }
      OUT=$2
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "unknown argument: $1" >&2
      usage
      exit 2
      ;;
  esac
done
mkdir -p "$OUT"
OUT=$(cd "$OUT" && pwd)

command -v xcrun >/dev/null || { echo "xcrun not found; install Xcode command line tools" >&2; exit 1; }
command -v codesign >/dev/null || { echo "codesign not found; install Xcode command line tools" >&2; exit 1; }
SDK=$(xcrun --sdk iphonesimulator --show-sdk-path) || { echo "iPhone Simulator SDK unavailable; select an Xcode installation" >&2; exit 1; }

cd "$ROOT"
cargo build -p ios-demo --target aarch64-apple-ios-sim
LINK_LOG="$OUT/native-static-libs.log"
if cargo rustc -p ios-demo --target aarch64-apple-ios-sim --lib -- --print native-static-libs >"$LINK_LOG" 2>&1; then
  LINK_FLAGS=$(python3 - "$LINK_LOG" <<'PY'
import re, sys
text = open(sys.argv[1], encoding="utf-8").read()
lines = [line.split("native-static-libs:", 1)[1].strip() for line in text.splitlines() if "native-static-libs:" in line]
print(lines[-1] if lines else "")
PY
)
else
  LINK_FLAGS=
fi
if [[ -z "$LINK_FLAGS" ]]; then
  LINK_FLAGS='-framework Security -framework CoreFoundation -framework UIKit -framework QuartzCore -framework Foundation -framework CoreGraphics -framework CoreText -framework Metal -liconv -lSystem -lc -lm'
fi

CLANG_FLAGS=(--sdk iphonesimulator clang -arch arm64 -mios-simulator-version-min=17.0 -isysroot "$SDK" -fobjc-arc -O2)
xcrun "${CLANG_FLAGS[@]}" -c "$ROOT/tools/ios/main.m" -o "$OUT/main.o"
# shellcheck disable=SC2086
xcrun "${CLANG_FLAGS[@]}" "$OUT/main.o" "$ROOT/target/aarch64-apple-ios-sim/debug/libios_demo.a" $LINK_FLAGS -o "$OUT/AyasDemo"
APP="$OUT/AyasDemo.app"
rm -rf "$APP"
mkdir -p "$APP"
cp "$OUT/AyasDemo" "$APP/AyasDemo"
cat >"$APP/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>dev.arcaned7.ayas.demo</string>
  <key>CFBundleExecutable</key><string>AyasDemo</string>
  <key>CFBundleName</key><string>Ayas Demo</string>
  <key>CFBundleDisplayName</key><string>Ayas Demo</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>MinimumOSVersion</key><string>17.0</string>
  <key>NSCameraUsageDescription</key><string>Camera access is used when an app requests camera permission.</string>
  <key>NSMicrophoneUsageDescription</key><string>Microphone access is used when an app requests microphone permission.</string>
  <key>NSPhotoLibraryUsageDescription</key><string>Photo library access is used when an app requests photos permission.</string>
  <key>UILaunchScreen</key><dict/>
  <key>UISupportedInterfaceOrientations</key><array><string>UIInterfaceOrientationPortrait</string></array>
  <key>CFBundleSupportedPlatforms</key><array><string>iPhoneSimulator</string></array>
  <key>DTPlatformName</key><string>iphonesimulator</string>
</dict></plist>
PLIST
codesign --force --sign - "$APP"
echo "$APP"
