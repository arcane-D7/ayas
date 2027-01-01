#!/usr/bin/env bash
set -euo pipefail
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
APP=${1:-"$ROOT/build/ios/AyasDemo.app"}
EVIDENCE=${2:-"$ROOT/artifacts/m5"}
BUNDLE_ID=dev.arcaned7.ayas.demo
mkdir -p "$EVIDENCE"
LOG="$EVIDENCE/ios-run.log"

command -v xcrun >/dev/null || { echo "xcrun not found; simulator run requires Xcode" >&2; exit 1; }
UDID=$(xcrun simctl list devices available -j | python3 -c 'import json,sys; data=json.load(sys.stdin); devices=[d for group in data["devices"].values() for d in group if d.get("isAvailable") and d.get("name", "").startswith("iPhone")]; print(devices[0]["udid"] if devices else "")')
[[ -n "$UDID" ]] || { echo "no available iPhone simulator found" >&2; exit 1; }
cleanup() {
  xcrun simctl terminate "$UDID" "$BUNDLE_ID" >/dev/null 2>&1 || true
  xcrun simctl shutdown "$UDID" >/dev/null 2>&1 || true
  if [[ -n "${LAUNCH_PID:-}" ]]; then
    kill "$LAUNCH_PID" >/dev/null 2>&1 || true
    wait "$LAUNCH_PID" >/dev/null 2>&1 || true
  fi
}
trap cleanup EXIT
xcrun simctl boot "$UDID" || true
xcrun simctl bootstatus "$UDID" -b
xcrun simctl install "$UDID" "$APP"
xcrun simctl launch --console-pty "$UDID" "$BUNDLE_ID" >"$LOG" 2>&1 &
LAUNCH_PID=$!
for _ in $(seq 1 60); do
  if grep -Fq 'ios_demo: ready frames=2' "$LOG"; then
    xcrun simctl io "$UDID" screenshot "$EVIDENCE/ios-window.png"
    exit 0
  fi
  if ! kill -0 "$LAUNCH_PID" 2>/dev/null; then
    wait "$LAUNCH_PID" || true
    break
  fi
  sleep 1
done
cat "$LOG" >&2 || true
echo "iOS demo did not report two presented frames within 60 seconds" >&2
exit 1
