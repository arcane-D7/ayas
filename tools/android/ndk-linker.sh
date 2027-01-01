#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
NDK="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
if [[ -z "$NDK" ]]; then
  echo "ANDROID_NDK_HOME or ANDROID_NDK_ROOT must point to an installed Android NDK" >&2
  exit 2
fi
BIN="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
SYSROOT="$NDK/toolchains/llvm/prebuilt/linux-x86_64/sysroot"
if [[ ! -d "$BIN" || ! -d "$SYSROOT" ]]; then
  echo "Android NDK is missing the linux-x86_64 LLVM toolchain or sysroot: $NDK" >&2
  exit 2
fi
CLANG=""
for candidate in clang-18 clang-19 clang; do
  if [[ -x "$BIN/$candidate" ]]; then
    CLANG="$BIN/$candidate"
    break
  fi
done
if [[ -z "$CLANG" ]]; then
  echo "Android NDK has no executable clang-18, clang-19, or clang in $BIN" >&2
  exit 2
fi
if [[ "$(uname -m)" == x86_64 && -e /lib64/ld-linux-x86-64.so.2 ]]; then
  exec "$CLANG" --target=aarch64-linux-android26 --sysroot="$SYSROOT" "$@"
fi
command -v docker >/dev/null || { echo "docker required for x86_64 NDK clang on this host" >&2; exit 2; }
exec docker run --rm --platform linux/amd64 -v /srv/hermes-vm/data:/opt/data -v /tmp:/tmp ubuntu:24.04 "$CLANG" --target=aarch64-linux-android26 --sysroot="$SYSROOT" "$@"
