#!/usr/bin/env bash
set -euo pipefail
app=/work/m4-target/debug/notes
json=/tmp/notes-it.json
rm -f "$json"
AYAS_NOTES_FILE="$json" "$app" >/tmp/notes-app.log 2>&1 &
pid=$!
cleanup() { kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; }
trap cleanup EXIT
window=$(xdotool search --sync --name 'Ayas Notes' | head -n 1)
xdotool windowfocus --sync "$window"
xdotool mousemove --window "$window" 450 250 click 1
sleep 0.3
xdotool key ctrl+n
sleep 0.3
xdotool mousemove --window "$window" 500 90 click 1
xdotool key ctrl+a
xdotool type --clearmodifiers --delay 50 'Interaction Test'
xdotool mousemove --window "$window" 500 180 click 1
xdotool type --clearmodifiers --delay 50 'Body interaction line'
sleep 1
xwd -root -silent -out /tmp/notes.xwd
python3 /work/ayas/tools/m4-vm/xwd_to_png.py /tmp/notes.xwd /tmp/notes-screenshot.png >/tmp/png-size
python3 - "$json" <<'PY'
import json, sys
with open(sys.argv[1], encoding='utf-8') as file:
    data = json.load(file)
notes = data.get('notes', [])
assert any(n.get('title') == 'Interaction Test' and n.get('body') == 'Body interaction line' for n in notes), notes
print(f'notes-interaction: json ok notes={len(notes)}')
PY
xwd -root -silent -out /tmp/notes.xwd
python3 /work/ayas/tools/m4-vm/xwd_to_png.py /tmp/notes.xwd /tmp/notes-screenshot.png >/tmp/png-size
python3 - <<'PY'
import struct
p='/tmp/notes-screenshot.png'
data=open(p,'rb').read()
assert data[:8] == b'\x89PNG\r\n\x1a\n'
w,h=struct.unpack('>II', data[16:24])
assert w > 0 and h > 0
print(f'notes-interaction: screenshot bytes={len(data)} size={w}x{h}')
PY
