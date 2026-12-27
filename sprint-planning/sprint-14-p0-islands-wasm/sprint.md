# Sprint 14: P0 DOM hydration and wasm island bundle

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Islands: hydration engine + wasm bundle |
| **Sprint Goal** | `ayas-render-dom` hydrates SSR island DOM with a testable `Dom` trait (wasm32 web backend), `ayas-build` compiles detected `#[island]` functions into a wasm-bindgen bundle served as `/islands.js` + `/islands_bg.wasm`, and the `ISLANDS` gate builds a fixture island |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Renderer / Build |
| **Primary Owner** | Hermes orchestrator |
| **Source** | `docs/PRD.md` 5.3, 7.2, FR-V2; review 4.5; `PLAN-M1.md` |
| **Depends On** | Sprint 13 (`#[island]` markers), sprint 12 (static serving) |
| **Status** | ✅ Complete, commit 6cfffdc |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates (FMT, CLIPPY, TEST, DEPS, SIZE, DENY, DOC, WASM, SNAP, SCHEMA, ISLANDS, CLI). Checkpoint artifact: `artifacts/m1/sprint-14.json`.

## Tickets

### S14-001: `ayas-render-dom` engine

| Field | Value |
| --- | --- |
| **Ticket ID** | S14-001 |
| **Title** | `Dom` trait, `hydrate_root`, slot binding, dynamic attributes, listeners, mismatch fallback, wasm32 `web` backend |
| **Priority** | P0 |
| **Type** | Renderer |
| **Estimated Effort** | L |
| **Source Finding** | Review 4.5 (hydration); PRD FR-V2 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `Dom` abstraction (`kind`, `tag`, `children`, attrs, create/append/clear, `set_text`, `add_listener`) implemented by an in-memory fake DOM for host tests.
- [x] `hydrate_root` walks flattened children, binds `<ayas-slot data-ay>` nodes to `effect` closures that rebuild the slot from `Node` on change, binds dynamic attributes to effects, attaches listeners, and falls back to rebuilding children on mismatch.
- [x] wasm32 backend (`web.rs`): `web-sys` implementation with `Closure` listener storage; `hydrate_component(root, node)` exported.
- [x] Host tests: click updates slot text (3 -> 4 -> 5), dynamic attribute updates, mismatch rebuilds, fragment/static flattening.
- [x] Facade features: `ssr` (default: renderer + server) and `dom` (render-dom) so wasm crates do not pull axum/tokio.

### S14-002: Islands wasm build in `ayas-build`

| Field | Value |
| --- | --- |
| **Ticket ID** | S14-002 |
| **Title** | `scan_islands`, generated `.ayas/gen/islands` cdylib crate, `cargo build --target wasm32-unknown-unknown`, `wasm-bindgen --target web`, `islands-init.js` |
| **Priority** | P0 |
| **Type** | Build |
| **Estimated Effort** | M |
| **Source Finding** | PRD 5.4, 7.2; M1 exit |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Scanner finds `#[island]` functions in `app/` (including `_private` folders) and `components/`, generating one module per file and a `match` dispatch (id = lowercase fn name).
- [x] Generated crate depends on `ayas` with `default-features = false, features = ["dom"]`, wasm-bindgen 0.2.131, web-sys; `ayas_hydrate_all` queries `<ayas-island>` elements.
- [x] Outputs `islands.js`, `islands_bg.wasm`, `islands-init.js` in `.ayas/public`; errors are actionable (missing target, missing wasm-bindgen CLI).
- [x] `ayas dev` / `ayas build` run the islands build through `generate::prepare` / `build.rs`; `ayas build --release` passes `--release` to the wasm build.
- [x] Macro fix: `#[island]` keeps the function's visibility (pub) on the SSR wrapper.

### S14-003: `ISLANDS` gate and tooling

| Field | Value |
| --- | --- |
| **Ticket ID** | S14-003 |
| **Title** | `xtask ISLANDS` gate (fixture island to wasm + wasm-bindgen), CI workflow and CONTRIBUTING install wasm-bindgen 0.2.131 |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | S |
| **Source Finding** | Review 4.12 (gates); PLAN-M1 row 14 |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci` runs `ISLANDS`: fixture `app/_components/counter.rs` builds to wasm32-unknown-unknown, wasm-bindgen runs, outputs exist and `islands.js` exports `ayas_hydrate_all` (cached target dir `target/islands-gate-target`).
- [x] `.github/workflows/ci.yml` installs wasm-bindgen 0.2.131 prebuilt; `CONTRIBUTING.md` documents `cargo install wasm-bindgen-cli --version 0.2.131 --locked`.
- [x] Browser check on the VM: SSR island page loads `islands-init.js`, hydration runs, clicking the button changes "Clicks: 3" to "Clicks: 4" in a real browser.

### S14-004: Gate green, report committed, sprint status updated

| Field | Value |
| --- | --- |
| **Ticket ID** | S14-004 |
| **Title** | Run the gate, commit `artifacts/m1/sprint-14.json`, mark sprint complete |
| **Priority** | P0 |
| **Type** | DevOps |
| **Estimated Effort** | XS |
| **Source Finding** | Program rules (PLAN-M1.md) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `cargo xtask ci --report artifacts/m1/sprint-14.json` exits 0 on the VM.
- [x] The report file is committed on `main`.
- [x] `PLAN-M1.md` and this file carry `✅ Complete, commit <hash>`.

## Sprint Commit Message

```bash
git add -A
git commit -m "feat(render-dom): hydration + wasm islands (p0)

- S14-001: ayas-render-dom hydration engine and web backend
- S14-002: islands wasm build in ayas-build
- S14-003: ISLANDS gate and wasm-bindgen tooling
- S14-004: gate report artifacts/m1/sprint-14.json"
```
