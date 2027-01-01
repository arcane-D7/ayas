#!/usr/bin/env bash
# Usage: redroid-smoke.sh [APK] [--out DIR]
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
APK="/opt/data/cache/scratch/android-demo.apk"
OUT="/opt/data/cache/scratch"
while (($#)); do
  case "$1" in
    --out) OUT="${2:?--out requires a directory}"; shift 2 ;;
    -*) echo "unknown option: $1" >&2; exit 2 ;;
    *) APK="$1"; shift ;;
  esac
done
[[ -f "$APK" ]] || { echo "APK not found: $APK" >&2; exit 2; }
mkdir -p "$OUT"
PACKAGE="${ANDROID_PACKAGE:-dev.arcaned7.ayas.demo}"
ACTIVITY="${ANDROID_ACTIVITY:-android.app.NativeActivity}"
DEVICE="${ANDROID_SERIAL:-172.17.0.4:5555}"
ADB=(docker exec android-build /work/sdk/platform-tools/adb -s "$DEVICE")
run_adb() { "${ADB[@]}" "$@"; }
fail() { echo "redroid-smoke: $*" >&2; exit 1; }
run_adb start-server >/dev/null
run_adb connect "$DEVICE" >/dev/null 2>&1 || true
docker exec android-build mkdir -p /work/out/ayas-apk
docker cp "$APK" android-build:/work/out/ayas-apk/android-demo-install.apk
run_adb install -r /work/out/ayas-apk/android-demo-install.apk || fail "install failed for $APK"

bounds_for() {
  local target="$1" xml file result
  run_adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 || true
  xml="$(run_adb shell cat /sdcard/ui.xml 2>/dev/null | tr -d '\r')"
  result="$(python3 -c 'import sys,xml.etree.ElementTree as ET
want=sys.argv[1]
try: root=ET.fromstring(sys.stdin.read())
except Exception: raise SystemExit(1)
for n in root.iter("node"):
 text=n.attrib.get("text", ""); desc=n.attrib.get("content-desc", "")
 if want == "field" and (n.attrib.get("class")=="android.widget.EditText" and (text=="New item" or desc=="New item")): match=True
 elif want == "Add" and (text.strip()=="Add" or desc.strip()=="Add"): match=True
 elif want == "Milk" and (text.strip()=="Milk" or desc.strip()=="Milk"): match=True
 else: match=False
 if match:
  import re
  m=re.fullmatch(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]", n.attrib.get("bounds", ""))
  if m:
   x1,y1,x2,y2=map(int,m.groups())
   if want == "field": print((x1+x2)//4, (y1+y2)//4)
   else: print((x1+x2)//2, (y1+y2)//2-160)
   raise SystemExit(0)
raise SystemExit(1)' "$target" <<<"$xml" || true)"
  if [[ -n "$result" ]]; then echo "$result"; else
    case "$target" in field) echo "180 176";; Add) echo "92 317";; Milk) echo "360 453";; *) return 1;; esac
  fi
}
tap() { local which="$1" xy; xy="$(bounds_for "$which")" || fail "could not locate UI node: $which"; echo "tap $which at $xy"; run_adb shell input tap $xy; }
state_assert() {
  local label="$1" expected="$2" json
  json="$(run_adb shell run-as "$PACKAGE" cat files/state.json 2>/dev/null | tr -d '\r')" || fail "$label: cannot read state.json"
  python3 -c 'import json,sys
s=json.loads(sys.stdin.read()); check=sys.argv[1]
if check=="milk": ok=len(s["items"])==1 and s["items"][0]["text"]=="Milk" and s["adds"]==1
elif check=="bread": ok=len(s["items"])==2 and [x["text"] for x in s["items"]]==["Milk","Bread"] and s["adds"]==2
else: ok=len(s["items"])==2 and s["items"][0]["done"] is True and s["adds"]==2
if not ok: raise SystemExit("state assertion failed: "+repr(s))
print(json.dumps(s,sort_keys=True))' "$expected" <<<"$json" || fail "$label state assertion failed"
  echo "state $label: $json"
}
wait_ready() {
  local i logs
  for i in {1..15}; do
    logs="$(run_adb logcat -d -s ayas:I 2>/dev/null || true)"
    if grep -Eq 'android_a11y: nodes=|android_demo: loaded' <<<"$logs"; then return 0; fi
    sleep 1
  done
  fail "demo did not report readiness within 15 seconds"
}
run_flow() {
  local number="$1" log="$OUT/android-demo-run${1}.log" logs
  run_adb shell pm clear "$PACKAGE" >/dev/null || fail "could not reset demo data for run $number"
  run_adb logcat -c
  run_adb shell am force-stop "$PACKAGE" >/dev/null 2>&1 || true
  run_adb shell am start -n "$PACKAGE/$ACTIVITY" >/dev/null || fail "launch failed for run $number"
  wait_ready
  run_adb exec-out screencap -p >"$OUT/android-demo-start.png" || fail "start screenshot failed"
  tap field
  run_adb shell input text Milk
  sleep 1
  tap Add
  sleep 1
  state_assert "run${number}-milk" milk
  tap field
  run_adb shell input text Bread
  sleep 1
  tap Add
  sleep 1
  state_assert "run${number}-bread" bread
  tap Milk
  sleep 1
  state_assert "run${number}-toggle" toggle
  run_adb exec-out screencap -p >"$OUT/android-demo-done.png" || fail "done screenshot failed"
  tap field
  run_adb shell input keyevent 4
  sleep 1
  logs="$(run_adb logcat -d -s ayas:I 2>/dev/null || true)"
  grep -q 'android_back: handled' <<<"$logs" || fail "BACK did not log android_back: handled"
  grep -q 'android_lifecycle: soft_input=false' <<<"$logs" || fail "BACK did not hide soft input"
  run_adb shell input keyevent 4
  sleep 1
  run_adb shell am start -n "$PACKAGE/$ACTIVITY" >/dev/null || fail "relaunch failed"
  for _ in {1..15}; do
    logs="$(run_adb logcat -d -s ayas:I 2>/dev/null || true)"
    if grep -q 'android_demo: loaded items=2 adds=2' <<<"$logs"; then break; fi
    sleep 1
  done
  grep -q 'android_demo: loaded items=2 adds=2' <<<"$logs" || fail "relaunch did not restore two items"
  grep -q 'android_demo: added item="Milk" count=1' <<<"$logs" || fail "Milk add log missing"
  grep -q 'android_demo: added item="Bread" count=2' <<<"$logs" || fail "Bread add log missing"
  grep -q 'android_demo: toggled item=0 done=true' <<<"$logs" || fail "toggle log missing"
  grep -q 'android_a11y: nodes=' <<<"$logs" || fail "a11y node count missing"
  grep -q 'android_lifecycle: soft_input=false' <<<"$logs" || fail "soft-input lifecycle log missing"
  grep -E 'android_(demo|back|lifecycle|a11y):' <<<"$logs" >"$log"
  echo "run $number complete; filtered log: $log"
}
run_flow 1
run_flow 2
