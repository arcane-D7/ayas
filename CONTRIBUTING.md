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
