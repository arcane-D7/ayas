# Ayas: Development Charter

Version 1.0 · 2026-12-27 · applies to every crate in `arcane-D7/ayas`.

This file is normative: if a rule here conflicts with a habit, the rule wins.
Most rules are enforced mechanically by `cargo xtask ci` (see §13).

---

## 1. Repository layout

```
ayas/
├── Cargo.toml                 [workspace] members = ["crates/*", "examples/*", "xtask"]
├── rust-toolchain.toml        stable, pinned
├── rustfmt.toml  clippy.toml  deny.toml  .editorconfig  .gitignore
├── LICENSE-MIT  LICENSE-APACHE  README.md  CONTRIBUTING.md  SECURITY.md  CHANGELOG.md
├── crates/
│   └── ayas-<role>/
│       ├── Cargo.toml
│       ├── README.md          purpose, example, features (required)
│       ├── src/lib.rs         public surface only: re-exports + docs
│       ├── src/<module>.rs    ≤ 600 lines each
│       └── tests/             integration tests
├── xtask/                     ci | check-deps | check-size | bench | gen-schema
├── examples/                  hello, blog, islands, desktop-notes, android-demo
├── templates/                 files used by `ayas new`
├── tools/                     schema generators (not published)
└── docs/                      PRD.md, decisions.md, architecture-review-*.md, dev-charter.md
```

- One concept per file; a file that needs a table of contents is split.
- `lib.rs` contains only: crate docs, `mod`, `pub use`, and the crate error type.

## 2. Size limits (enforced)

| Rule | Limit | Gate |
|---|---|---|
| hand-written source file (`.rs`, `.css`) | **600 lines** hard, 450 soft | `xtask check-size` |
| function / method | 60 lines | clippy `too_many_lines` = warn → deny in CI |
| function parameters | 5 | clippy `too_many_arguments` |
| cyclic complexity | 10 | clippy `cognitive_complexity` |
| nesting depth | 4 | review + clippy `excessive_nesting` where available |
| doc file (`.md`) | 600 lines | review (reference docs `PRD.md` and `architecture-review-*.md` are exempt) |

- Generated files start with `// @generated - do not edit` (or `/* @generated */`) and are
  exempt from the line limit; they are listed in `xtask/generated.txt`.
- Splitting a file: move a cohesive concept into `src/<concept>.rs` (not arbitrary cuts).

## 3. Dependency law

- Layers (L0 lowest): L0 `ayas-elements`, `ayas-reactive`, `ayas-core`, `ayas-platform`;
  L1 `ayas-macros`, `ayas-router`, `ayas-render-ssr`, `ayas-render-dom`, `ayas-scene`,
  `ayas-gpu`, `ayas-style`, `ayas-cache`, `ayas-assets`; L2 `ayas-server`, `ayas-build`,
  `ayas-dev`, `ayas-cli`, `ayas`, `ayas-native`; L3 adapters `ayas-desktop`, `ayas-android`, `ayas-ios`,
  `ayas-edge`.
- A crate may depend only on its own layer or lower, never higher, never sideways
  unless listed as an allowed edge in `xtask/src/deps.rs` (reviewed there).
- L0/L1 crates have no `tokio`, `axum`, `hyper`, `tower` dependencies. Async lives in L2.
- `ayas-macros` depends only on `syn`, `quote`, `proc-macro2`, `proc-macro-crate` and
  `ayas-elements`.
- `ayas-core` has **no** `cfg(target_os = …)` and no platform code.
- All crates in the workspace share one version line and `edition = "2024"`.
- Adding a dependency: justify in the PR (why not std / why not an existing crate);
  `cargo-deny` must pass (licence allow-list: MIT, Apache-2.0, BSD-2/3, ISC, Unicode-3.0,
  Zlib; no copyleft in the default features).
- `default-features = false` on every dependency unless justified.

## 4. Modules: SOLID, DRY, isolation

- **Single responsibility:** one module = one concept; name it after the concept.
- **Open/closed:** extension through traits/registry (`StylePlugin`, `Rasterizer`,
  `CacheStore`, `Platform`), not by editing a central `match`.
- **Liskov / interface segregation:** traits are small; split a trait rather than add a
  method with `unimplemented!()`.
- **Dependency inversion:** core defines traits; adapters implement them. `ayas-platform`
  is the only place where OS types are named.
- **DRY:** schemas and constants come from a single source (`ayas-elements` generated
  tables, `ayas-core::consts`). If a value is needed in two crates, it lives lower.
  Duplicating a literal in a test is fine, in `src` is not.
- **Isolation:** no crate reaches into another's private module; no `pub(crate)` across
  crates; platform glue lives only in L3 crates; FFI blocks are wrapped in a safe function
  with a `// SAFETY:` comment.
- Prefer pure functions; side effects at the edges (I/O, GPU, time, env) behind a trait.

## 5. Public API and documentation

- `#![missing_docs = "deny"]` in every library crate; `#![forbid(unsafe_code)]` unless the
  crate is an adapter (then `#![deny(unsafe_op_in_unsafe_fn)]`).
- Every public item has a doc comment; every crate has a runnable example in its README or
  crate docs (compiled in CI as doctest).
- Public enums/structs that may grow use `#[non_exhaustive]`.
- Do not expose foreign types except the shared vocabulary re-exported deliberately in
  `ayas::http` (`http`, `http-body`), `ayas::bytes` (`bytes`) and `ayas::serde`.
  Anything else gets a newtype.
- No `pub use` of a private module's items from another crate's internals.
- Deprecations: `#[deprecated(since = "x.y", note = "use …")]` + CHANGELOG entry.

## 6. Errors and panics

- Libraries: `thiserror` enum per crate (`<Crate>Error`), `Result<T, crate::Error>`;
  no `anyhow` in library crates (allowed in `ayas-cli`, `xtask`, tests).
- No `unwrap()` / `expect()` in library code except with a `// INVARIANT:` comment proving
  why it cannot fail; clippy `unwrap_used`/`expect_used` denied for `crates/`.
- No `panic!`/`todo!`/`unimplemented!` reaching a user path; `unreachable!()` needs a proof
  comment.
- Error messages are lowercase, specific, and actionable; include the offending value when
  safe (never secrets).
- Errors returned to the browser hold a stable `code` and a generic message in prod.

## 7. Unsafe

- `unsafe` is allowed only in `ayas-android`, `ayas-ios`, `ayas-desktop` (FFI/OS handles)
  and inside a documented block in `ayas-gpu`/`ayas-scene` if a profiling win is proven.
- Every `unsafe` block: `// SAFETY: …` explaining the invariant it relies on.
- Miri runs on the adapter-independent crates in CI where feasible; `cargo geiger` report
  is a review artifact, not a gate.

## 8. Features

- Additive only: enabling a feature never breaks code.
- Document every feature in `Cargo.toml` comments and the crate README.
- Library default features are empty except the façade (`ayas`), which defaults to `ssr`.
- Feature combinations used by CI: `--no-default-features`, `--all-features`,
  the façade preset (`ssr`, `dom`, `gpu`, `server`) at minimum.
- No feature may enable `std`-only code in wasm builds.

## 9. Tests

- Unit tests live next to code inside `#[cfg(test)] mod tests`.
- Integration tests live in `crates/<crate>/tests/`.
- Every public function: at least one test or a doctest. Target: ≥ 80 % line coverage on
  L0/L1 crates (`cargo llvm-cov` gate, report-only until M1).
- Golden tests with `insta` (HTML, CSS, display list, a11y tree).
- Macro errors with `trybuild` snapshots.
- A shared conformance suite in `ayas-test-support`: a renderer implementation must pass
  the same cases as the others (element, attr, text, conditional, keyed list, event).
- No network in tests; no time-dependent tests (inject time).
- Test names state behaviour: `returns_none_when_id_malformed`.

## 10. Naming

- Crates `ayas-*`; modules `snake_case` singular (`router`, `style`, `a11y`, not `utils`
  or `helpers`; a module called `utils` is a smell).
- Types `UpperCamel`; traits adjectives/capabilities (`Rasterizer`, `StylePlugin`).
- Abbreviations allowed: `id`, `url`, `css`, `dom`, `gpu`, `ssr`, `wasm`, `a11y`, `ime`.
- Events match the HTML API (`onclick`, `oninput`).
- Env vars `AYAS_*`; config keys `ayas.toml` snake_case.

## 11. Generated code

- Header `// @generated - do not edit`; source template in `tools/`; regeneration via
  `cargo xtask gen-schema`.
- CI verifies generated files are up to date (`git diff --exit-code` after regeneration).

## 12. Commits and pull requests

- Conventional Commits: `feat(core): …`, `fix(style): …`, `docs: …`, `refactor: …`,
  `test: …`, `perf: …`, `build: …`, `ci: …`, `chore: …`.
- One concern per PR; PR body lists touched crates and the gate output.
- A PR that changes public behaviour updates `CHANGELOG.md` under `Unreleased`.
- Any decision that changes a `D-xx` needs a new entry in `docs/decisions.md` (status,
  date, reason), no silent reversals.

## 13. CI gates: `cargo xtask ci`

1. `cargo fmt --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo nextest run --workspace` + `cargo test --doc`
4. `cargo xtask check-deps` (layer law, forbidden edges)
5. `cargo xtask check-size` (≤600 lines, generated exempt)
6. `cargo deny check` (licences, advisories, bans, sources)
7. `cargo doc --workspace --no-deps` with `RUSTDOCFLAGS="-D warnings"`
8. wasm32 build of the client crates (`cargo check -p ayas-render-dom --target wasm32-unknown-unknown`)
9. `insta` snapshot check
10. `cargo xtask gen-schema --check`

Benchmarks: `cargo xtask bench` (criterion); regressions > 10 % on the budgeted benches
block a release, not a PR (until the baseline is stable).

## 14. Definition of Done (every PR)

- [ ] code + tests + docs (rustdoc, README if behaviour changed)
- [ ] `cargo xtask ci` green
- [ ] no new dependency without justification
- [ ] no file over the limit, no `utils.rs`
- [ ] CHANGELOG entry if user-visible
- [ ] `docs/decisions.md` updated if a decision changed

## 15. Performance rules

- No allocation in the render hot path per frame without a measurement; prefer `Bytes`,
  `SmallVec`, interning, and reuse buffers.
- Every optimisation PR carries a benchmark number (before/after), no "feels faster".
- Budgets from PRD §11 are the reference; `ayas doctor` reports them.
- `cargo bench` compares against the committed baseline; > 10 % regression needs a note.

## 16. Security rules

- Never log or embed secrets; secrets never cross into the wasm bundle (a `server-only`
  marker type makes leaking one a compile error).
- HTML escaping is the default; `raw_html!` is explicit and reviewed.
- `#[server]` endpoints validate `Origin`/`Sec-Fetch-Site` by default (CSRF).
- CSP generated per response with a nonce for hydration scripts; no inline script without
  nonce.
- Dependencies: `cargo-deny` (advisories), `cargo audit` on a schedule; new crates reviewed
  for licence and maintenance.
