# Sprint 74: P0 Shared native core crate

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Shared native core crate |
| **Sprint Goal** | Extract the winit-free native host logic and the `NativeApp` contract from `ayas-desktop` into a new L2 crate `ayas-native` so Android and iOS hosts reuse the same focus, text edit, shortcut, menu, overlay, accessibility and damage-render code, with zero behaviour change on desktop |
| **Duration Estimate** | ~1 day |
| **Priority** | P0 |
| **Sprint Type** | Refactor |
| **Primary Owner** | Hermes orchestrator (writer subagent batch) |
| **Source** | `sprint-planning/PLAN-M5.md` sprint 74; PRD section 7.9, review 4.1 |
| **Depends On** | Sprint 73 |
| **Status** | ✅ Complete, commit 276a41a |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket remains incomplete.**

## Health Check Commands

- `cargo xtask ci --report artifacts/m5/sprint-74.json` (twelve gates)
- `cargo test -p ayas-native -p ayas-desktop`
- `cargo build -p ayas-desktop --features window-tests --bin window_smoke`
- `cargo build -p desktop-notes --features smoke --bin notes_smoke`

## Sprint Goal Statement

Sprint 73 proved the Android NativeActivity + wgpu path with a stand-alone spike.
Before building the real Android host (sprint 75) and the iOS host (sprint 80), the
host-neutral pieces already written and tested for desktop must live in one crate.
Duplicating focus traversal, UTF-8 editing, shortcut parsing, menu state, overlay
decorations, the AccessKit scene builder and the damage-to-surface render helper
would fork behaviour across three adapters.

This sprint is a pure extraction: move the modules, adjust visibility and the one
winit type used by `host_render`, rename the app trait to `NativeApp`, and keep
`ayas-desktop` re-exporting everything it exported before. Desktop behaviour must
not change and every existing test must still pass.

## Module map (source in `crates/ayas-desktop/src/`, lines as of sprint 73)

| Module | Lines | Notes |
| --- | --- | --- |
| `focus.rs` | 155 | pure, uses `ayas_scene` and `ayas_core::Event` |
| `text_edit.rs` + `text_edit/decorations.rs` | 324 + 122 | pure, uses `ayas_scene` text metrics |
| `shortcut.rs` | 273 | pure, `ayas_core::Event` |
| `menu.rs` | 315 | pure; `use crate::shortcut::{Shortcut, ShortcutBinding}` becomes `crate::shortcut::...` inside the new crate |
| `overlay.rs` | 114 | pure paint-only decorations, `ayas_scene` |
| `accessibility.rs` | 163 | `accesskit 0.25` + `ayas_scene` scene mapping |
| `host_damage.rs` | 104 | `DamagePath`, `damage_path`, `scale_damage_rects`; make public with docs |
| `host_render.rs` | 162 | `SurfaceRender`, `render_surface`; replace `winit::dpi::PhysicalSize<u32>` with a plain `PixelSize { width: u32, height: u32 }` (or `(u32, u32)`) and make items public with docs |

Stay in `ayas-desktop`: `host.rs`, `host_helpers.rs`, `input.rs`, `platform.rs`,
`bin/window_smoke.rs` (the last three are winit/arboard/OS specific).

## Tickets

### S74-001: Create `ayas-native` and move the host-neutral modules

| Field | Value |
| --- | --- |
| **Ticket ID** | S74-001 |
| **Title** | L2 crate `ayas-native` with the eight moved modules, their tests, docs and metadata |
| **Priority** | P0 |
| **Type** | Refactor |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Context

`ayas-native` depends only on L0/L1 crates: `ayas-core`, `ayas-scene`, `ayas-gpu`
(for `host_render`/`host_damage`), plus `accesskit = "0.25"`. It must not depend on
winit, arboard, winit, accesskit_winit, tokio or any L2+ crate. Use the same crate
metadata as siblings (`description`, `version.workspace`, `edition.workspace`,
`license.workspace`, `repository.workspace`, `rust-version.workspace`,
`[lints] workspace = true`), `#![forbid(unsafe_code)]` and `#![deny(missing_docs)]`,
plus a README.md. The name was checked free on crates.io (HTTP 404 on 2026-12-31).

`xtask/src/deps.rs`: add `"ayas-native"` to layer `Some(2)`. `tools/reserve-crates.sh`:
add `ayas-native`. (Orchestrator updates `docs/PRD.md`, `docs/architecture-review-01.md`
and `docs/dev-charter.md` in the docs commit; do not edit `docs/`.)

#### Acceptance Criteria

- [x] `crates/ayas-native` exists, compiles on host and owns the modules and unit
      tests listed in the module map; moved tests stay with their module and total
      test count does not drop.
- [x] Public items carry doc comments (`missing_docs` denied); files stay under 600
      lines; `#![forbid(unsafe_code)]`.
- [x] `host_render.rs` no longer mentions winit; callers in `ayas-desktop` build a
      `PixelSize` from the winit physical size without changing behaviour.
- [x] `xtask/src/deps.rs` maps `ayas-native` to L2 and `tools/reserve-crates.sh`
      reserves the name; the DEPS gate passes (`cargo xtask ci --quick` or the DEPS
      check directly).
- [x] No file outside `crates/ayas-native`, `crates/ayas-desktop`, `xtask/src/deps.rs`,
      `tools/reserve-crates.sh` and `Cargo.lock` is changed by this ticket.

### S74-002: `NativeApp` trait and desktop re-exports

| Field | Value |
| --- | --- |
| **Ticket ID** | S74-002 |
| **Title** | Move the app contract to `ayas_native::NativeApp`; desktop keeps `DesktopApp` name via re-export plus a `DesktopPlatformApp` hook |
| **Priority** | P0 |
| **Type** | Refactor |
| **Estimated Effort** | M |
| **Status** | 🔄 Planned |

#### Context

`DesktopApp` (in `crates/ayas-desktop/src/lib.rs`) has twelve methods; all are
platform neutral except `on_platform(&mut self, DesktopPlatform)`. Move the body to
`ayas_native::NativeApp` unchanged (same default methods and docs). In
`ayas-desktop`:

- `pub use ayas_native::NativeApp as DesktopApp;` keeps existing imports working.
- Add `pub trait DesktopPlatformApp { fn on_platform(&mut self, _platform: DesktopPlatform) {} }`
  for the desktop-only service hook, and require `A: DesktopApp + DesktopPlatformApp`
  in the host functions/structs (`host.rs`, `run`, `run_with_options`, `Desktop`).
- Re-export the moved modules from `ayas-desktop` so `ayas_desktop::focus`,
  `text_edit`, `shortcut`, `menu`, `overlay`, `accessibility` keep working (`pub use ayas_native::focus;` etc.). `host_damage` and `host_render` stay available to the
  desktop host from `ayas_native` (no need to re-export them publicly if unused).
- Update the two in-repo apps: `crates/ayas-desktop/src/bin/window_smoke.rs` implements
  `NativeApp` (no platform hook); `examples/desktop-notes/src/app.rs` implements
  `NativeApp` plus `DesktopPlatformApp` (move `on_platform` there) and imports the
  trait from `ayas_desktop::DesktopPlatformApp`.
- `crates/ayas-desktop/Cargo.toml` adds `ayas-native = { path = "../ayas-native" }`.

#### Acceptance Criteria

- [x] No `DesktopApp` method signature lost; the trait body is identical to the old
      one minus `on_platform`, with docs mentioning that `on_event`/`on_node_event`
      and the focus/shortcut/value hooks are shared by all native hosts.
- [x] `ayas-desktop` compiles with all its public modules still reachable under the
      same paths; `window_smoke` and `desktop-notes` compile.
- [x] All `ayas-desktop` tests pass unchanged in behaviour; any test edits are only
      trait-path or impl updates, not assertion changes.
- [x] `cargo clippy --workspace --all-targets -- -D warnings` is clean (no new
      `#[allow]` except where one already existed in the moved code).

### S74-003: Verification and regression evidence

| Field | Value |
| --- | --- |
| **Ticket ID** | S74-003 |
| **Title** | Prove the extraction is behaviour-neutral across the workspace |
| **Priority** | P0 |
| **Type** | Test |
| **Estimated Effort** | S |
| **Status** | 🔄 Planned |

#### Acceptance Criteria

- [x] `cargo test -p ayas-native -p ayas-desktop` passes and the counts of moved
      module tests match the pre-move counts (report both numbers).
- [x] `cargo xtask ci --quick` passes (FMT, CLIPPY, SIZE) and `cargo deny check`
      stays green.
- [x] `cargo build -p ayas-desktop --features window-tests --bin window_smoke` and
      `cargo build -p desktop-notes --features smoke --bin notes_smoke` succeed.
- [x] Report lists every changed file, the new test totals and any public path that
      changed (orchestrator runs the full 12-gate before the commit).

## Completion notes

- Commit `276a41a`, gate report `artifacts/m5/sprint-74.json` (12/12 PASS).
- New crate `ayas-native` (L2): 8 modules plus their tests (21 native tests); 8 desktop
  tests remain in `ayas-desktop`; total 29 passed.
- `DesktopApp` is now `ayas_desktop::DesktopApp`, a re-export of
  `ayas_native::NativeApp`; `DesktopPlatformApp::on_platform` is the desktop-only
  hook. `ayas_native::host_render` uses `PixelSize` instead of winit types.
- `xtask/src/deps.rs` maps `ayas-native` to L2, `tools/reserve-crates.sh` lists the
  name (crates.io 404). Docs updated in D-24, PRD 5.1, review 4.1 and the charter.
- Desktop smoke builds pass; the native CI job re-runs the runtime smokes.

## Sprint commit message

```bash
git add -A
git commit -m "refactor(native): extract the shared native host core into ayas-native (p0)

- S74-001: ayas-native L2 crate with focus, text edit, shortcut, menu, overlay, a11y and render helpers
- S74-002: NativeApp trait with desktop re-exports and a desktop platform hook
- S74-003: workspace tests, builds and clippy stay green"
```
