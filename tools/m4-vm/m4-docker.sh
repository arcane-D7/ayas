#!/usr/bin/env bash
set -euo pipefail
IMAGE=ayas-m4-env:latest
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
SCRATCH=${TMPDIR:-/tmp}
xvfb=0
copies=()
while [[ $# -gt 0 ]]; do
  case "$1" in
    --xvfb) xvfb=1; shift ;;
    --copy) [[ $# -ge 2 ]] || { echo '--copy requires container:host' >&2; exit 2; }; copies+=("$2"); shift 2 ;;
    *) break ;;
  esac
done
[[ $# -gt 0 ]] || { echo 'usage: m4-docker.sh [--xvfb] [--copy container-path:host-path]... command [args...]' >&2; exit 2; }
name="m4-run-$$"
tarfile="$SCRATCH/.stage-${name}.tar"
cleanup() { docker rm -f "$name" >/dev/null 2>&1 || true; rm -f "$tarfile"; }
trap cleanup EXIT
docker create --name "$name" --mount source=m4-cargo-target,target=/work/m4-target \
  -e CARGO_TARGET_DIR=/work/m4-target -e DISPLAY=:99 \
  -e LIBGL_ALWAYS_SOFTWARE=1 -e WGPU_BACKEND=vulkan \
  "$IMAGE" sleep infinity >/dev/null
docker start "$name" >/dev/null
tar -C "$ROOT" --exclude=target --exclude=.git --exclude=node_modules --exclude=build --exclude=dist -cf "$tarfile" .
docker cp "$tarfile" "$name:/tmp/src.tar" >/dev/null
docker exec -d "$name" sh -c 'mkdir -p /work/ayas; tar -xf /tmp/src.tar -C /work/ayas && echo ok > /tmp/stage.done'
for _ in $(seq 1 60); do docker exec "$name" test -f /tmp/stage.done && break; sleep 1; done
docker exec "$name" test -f /tmp/stage.done || { echo 'workspace staging timed out' >&2; exit 1; }
if [[ $xvfb == 1 ]]; then
  docker exec -d "$name" sh -c 'mkdir -p /tmp/.X11-unix; Xvfb :99 -screen 0 1280x800x24 >/tmp/xvfb.log 2>&1'
  sleep 2
fi
docker exec -d "$name" sh -c '"$@" >/tmp/m4-run.out 2>&1; echo $? >/tmp/m4-run.rc' m4-run "$@"
for _ in $(seq 1 300); do docker exec "$name" test -f /tmp/m4-run.rc && break; sleep 1; done
if ! docker exec "$name" test -f /tmp/m4-run.rc; then echo 'command timed out after 300s' >&2; docker exec "$name" cat /tmp/m4-run.out >&2 || true; exit 124; fi
docker cp "$name:/tmp/m4-run.out" "$SCRATCH/.m4-run-${name}.out" >/dev/null
docker exec "$name" cat /tmp/m4-run.rc > "$SCRATCH/.m4-run-${name}.rc"
cat "$SCRATCH/.m4-run-${name}.out"
rc=$(<"$SCRATCH/.m4-run-${name}.rc")
for item in "${copies[@]}"; do
  src=${item%%:*}; dst=${item#*:}
  [[ "$src" != "$item" && -n "$dst" ]] || { echo "invalid --copy: $item" >&2; exit 2; }
  mkdir -p "$(dirname "$dst")"
  docker cp "$name:$src" "$dst"
  printf 'm4-docker: copied %s -> %s bytes=%s\n' "$src" "$dst" "$(wc -c < "$dst" | tr -d ' ')"
done
rm -f "$SCRATCH/.m4-run-${name}.out" "$SCRATCH/.m4-run-${name}.rc"
exit "$rc"
