#!/usr/bin/env bash
set -euo pipefail

run_step() {
  local label="$1"
  shift
  printf '==> %s\n' "$label"
  "$@"
  printf 'PASS: %s\n' "$label"
}

run_step 'install x86_64-pc-windows-gnu target' rustup target add x86_64-pc-windows-gnu
run_step 'install aarch64-apple-darwin target' rustup target add aarch64-apple-darwin
run_step 'check ayas-desktop for x86_64-pc-windows-gnu' cargo check -p ayas-desktop --target x86_64-pc-windows-gnu
run_step 'check ayas-desktop for aarch64-apple-darwin' cargo check -p ayas-desktop --target aarch64-apple-darwin
run_step 'check desktop-notes for x86_64-pc-windows-gnu' cargo check -p desktop-notes --target x86_64-pc-windows-gnu
run_step 'check desktop-notes for aarch64-apple-darwin' cargo check -p desktop-notes --target aarch64-apple-darwin
