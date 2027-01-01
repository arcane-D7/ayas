# Contributing to Ayas

## Development setup

- Install `rustup` and let it read `rust-toolchain.toml`: `rustup show`.
- Add the wasm target used by the `WASM` gate:
  `rustup target add wasm32-unknown-unknown`.
- Install the gate tools:

      cargo install cargo-nextest --version 0.9.154 --locked
      cargo install cargo-deny --version 0.20.2 --locked
      cargo install cargo-insta --version 1.49.0 --locked
      cargo install wasm-bindgen-cli --version 0.2.131 --locked   # or the prebuilt release binary

## Gate

One command runs every gate (fmt, clippy, tests, dependency law, file size, deny, docs, schema, islands wasm, CLI smoke):

    cargo xtask ci

`cargo xtask ci --quick` runs fmt, clippy and the size check only.
`cargo xtask ci --report artifacts/m0/sprint-NN.json` writes the JSON checkpoint.

## CI scope

`.github/workflows/ci.yml` starts with a `changes` job that classifies the diff
before any build job starts:

- docs, plan, artifacts and root prose (`docs/`, `sprint-planning/`, `artifacts/`,
  `README.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, `SECURITY.md`, licences): no
  build job runs.
- web and fullstack crates only: the four-OS `gate` matrix runs.
- desktop paths: `gate` plus `native` (four OS); Android paths: `gate` plus
  `android`; iOS paths: `gate` plus `ios`.
- shared native crates (`ayas`, `ayas-native`, `ayas-scene`, `ayas-gpu`,
  `ayas-style`, `ayas-platform`, `ayas-core`, `ayas-elements`, `ayas-reactive`,
  `ayas-fiber`, `ayas-macros`), `Cargo.toml`/`Cargo.lock`,
  `rust-toolchain.toml`, `vendor/`, `xtask/` or the workflow file: every job.

Force a full health check (all ten jobs) in any of these ways:

- run the workflow manually with the `full` input (default true),
- set the repository variable `AYAS_CI_FULL=1` (keep it while a checkpoint or
  release cycle needs every push to run everything, then remove it),
- put `[ci full]` in the commit message,
- push a new branch (no previous commit) or a diff that cannot be computed; the
  job falls back to running everything.

## Commits and pull requests

- Conventional Commits: `feat(core): ...`, `fix(style): ...`, `docs: ...`, `chore: ...`.
- One concern per PR; the PR body names the touched crates and pastes the gate result.
- A public behaviour change updates `CHANGELOG.md` under `Unreleased`.
- A changed decision gets a new entry in `docs/decisions.md`; never reverse one silently.
- Development rules (600-line limit, dependency layers, errors, tests) live in
  `docs/dev-charter.md`.
- Technical English everywhere: docs, code comments, commit messages.
- No em dash or en dash in any file; use a comma, a period or parentheses.
- Every PR must be green: `cargo xtask ci` exits 0 before review.
