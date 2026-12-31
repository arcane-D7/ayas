#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
NDK="${ANDROID_NDK_HOME:-${ANDROID_NDK_ROOT:-}}"
if [[ -z "$NDK" || ! -x "$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android26-clang" ]]; then
  echo "ANDROID_NDK_HOME must point to an NDK with linux-x86_64 clang" >&2; exit 2
fi
CLANG="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/clang-18"
SYSROOT="$NDK/toolchains/llvm/prebuilt/linux-x86_64/sysroot"
if [[ "$(uname -m)" == x86_64 && -e /lib64/ld-linux-x86-64.so.2 ]]; then exec "$CLANG" --target=aarch64-linux-android26 --sysroot="$SYSROOT" "$@"; fi
command -v docker >/dev/null || { echo "docker required for x86_64 NDK clang on this host" >&2; exit 2; }
exec docker run --rm --platform linux/amd64 -v /srv/hermes-vm/data:/opt/data -v /tmp:/tmp ubuntu:24.04 "$CLANG" --target=aarch64-linux-android26 --sysroot="$SYSROOT" "$@"
