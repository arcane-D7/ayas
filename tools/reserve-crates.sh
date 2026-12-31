#!/usr/bin/env bash
# Reserve the ayas-* crate names on crates.io with placeholder 0.0.1 releases.
#
# Requires an authenticated cargo (`cargo login` or CARGO_REGISTRY_TOKEN) and network.
# Usage: tools/reserve-crates.sh [--dry-run]
#
# Notes:
# - crates.io has no reservation API; a name is taken only by publishing a crate.
# - Placeholders are real crates (MIT OR Apache-2.0) with a one-line lib and a README that
#   points at https://github.com/arcane-D7/ayas. They are yanked/replaced by real releases
#   as milestones land; version numbers 0.0.x are reserved for this purpose.
set -euo pipefail

DRY=""
[ "${1:-}" = "--dry-run" ] && DRY="--dry-run"

NAMES=(
  ayas ayas-cli ayas-elements ayas-reactive ayas-core ayas-macros ayas-router
  ayas-render-ssr ayas-render-dom ayas-scene ayas-gpu ayas-style ayas-server
  ayas-cache ayas-assets ayas-build ayas-dev ayas-platform ayas-desktop
  ayas-native ayas-android ayas-ios ayas-edge ayas-test-support ayas-script ayas-primitives ayas-mcp
)

ROOT="$(mktemp -d)"
trap 'rm -rf "$ROOT"' EXIT

for name in "${NAMES[@]}"; do
  dir="$ROOT/$name"
  mkdir -p "$dir/src"
  cat > "$dir/Cargo.toml" <<EOF
[package]
name = "$name"
version = "0.0.1"
edition = "2024"
license = "MIT OR Apache-2.0"
repository = "https://github.com/arcane-D7/ayas"
description = "Ayas: Rust full-stack, multi-target UI framework (name placeholder; see repo)"
publish = true
EOF
  cat > "$dir/src/lib.rs" <<'EOF'
//! Placeholder crate reserving the `ayas-*` crate name.
//!
//! The real implementation lives in <https://github.com/arcane-D7/ayas>.
EOF
  (cd "$dir" && cargo publish --allow-dirty --no-verify $DRY 2>&1 | sed "s/^/[$name] /") || {
    echo "!! failed to publish $name (maybe already taken)" >&2
  }
done
