# Changelog

All notable changes to this project are documented in this file.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
this project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Workspace bootstrap: root `Cargo.toml` (resolver 3, edition 2024, version line
  `0.1.0-dev`), pinned toolchain `1.99.0`, and the format, lint and deny configuration.
- `xtask` runner: `cargo xtask ci`, `ci --quick`, `ci --report <path>`, `check-deps`
  and `check-size`.
- Repository meta files (`CONTRIBUTING.md`, `SECURITY.md`) and the CI workflow
  (`.github/workflows/ci.yml`).
