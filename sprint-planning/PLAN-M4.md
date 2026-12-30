# PLAN-M4: Ayas native

Status: complete (2026-12-30); gap closure in `PLAN-M4.1.md` and ADR D-22. Exit criterion from PRD section 12: `ayas-scene` +
`ayas-gpu` (wgpu/vello) + `ayas-desktop` + exemplar app; a11y from the MVP; native
notes app on Linux using the same `rsx!`.

## Rules

- One sprint = one commit (`feat(...)`/`fix(...)`) plus docs commit
  `docs(sprint-NN): record completion hash`, push to `main`.
- Every sprint closes with `cargo xtask ci --report artifacts/m4/sprint-NN.json` green
  (12 gates). A gate that cannot run is FAIL, never SKIP.
- Native GPU/window checks that need a graphics adapter run in the Docker environment
  `tools/m4-vm/m4-docker.sh` (image `ayas-m4-env`: Xvfb + Mesa lavapipe software
  Vulkan). Default workspace tests must stay runnable on the host without a GPU; GPU
  integration tests are feature-gated (`--features gpu-tests`) and run in Docker by
  the orchestrator, with the real output recorded in the sprint notes.
- 100% of tickets per sprint; orchestrator writes tickets, dispatches one writer
  subagent per sprint, reviews, runs the gate and commits.
- English only in repo text; no em/en dash; files <= 600 lines; `#![forbid(unsafe_code)]`
  in new crates; tests for every behaviour change; existing templates and CLI gate
  stay green.
- Layer law: `ayas-platform` L0 (no deps), `ayas-scene` L1 (core; same-layer edge to
  ayas-style), `ayas-gpu` L1 (scene, platform; wgpu), `ayas-desktop` L3 (gpu, platform;
  winit/accesskit). Update `xtask/src/deps.rs` with each crate and allowed same-layer
  edge; no L0/L1 crate takes tokio/axum.

## Sprints

| Sprint | Name | Type | Exit evidence | Status |
| --- | --- | --- | --- | --- |
| 56 | `ayas-platform` + scene display list and diff | feat | platform capability traits/mocks; geometry, display list ops, deterministic stable hash, damage diff (unchanged -> empty, changed -> minimal rects); tests; layer map | ✅ Complete, commit 6e81f90 |
| 57 | Scene layout: Node/Style -> taffy -> layout + display list | feat | taffy 0.17 flex/grid subset, class -> native Style resolution, text measurement stub, display list from Node tree with node ids; insta snapshots; tests | ✅ Complete, commit 19bfc28 |
| 58 | Scene text, a11y tree and hit testing | feat | parley text layout in scenes, glyph run ops, a11y tree mapping (core a11y), hit test and focus order; tests | ✅ Complete, commit 40609de |
| 59 | `ayas-gpu` wgpu core: device/surface, solid and rounded shapes | feat | wgpu 31 context, headless texture target, WGSL pipelines for rect/rrect/clip, display list renderer, readback; feature-gated GPU tests run in Docker with real pixel assertions; host unit tests | ✅ Complete, commit bf0050c |
| 60 | `ayas-gpu` text atlas, layers and images | feat | glyph atlas + text pipeline, shadows, layers, image blits; Docker render tests + PNG/checksum proofs; host compile/unit tests | ✅ Complete, commit 1714271 |
| 61 | `ayas-desktop` winit host and input | feat | winit 0.30 window, wgpu surface, redraw loop, DPI/resize, winit events mapped to `EventPayload`, pointer/keyboard/text/focus dispatch; compile on host, Xvfb window smoke in Docker | ✅ Complete, commit 9960807 |
| 62 | Desktop a11y (AccessKit) and editable input | feat | AccessKit adapter from core a11y tree, focus traversal and activation, IME/text editing with selection; pure mapping tests + Docker smoke | ✅ Complete, commit 4ad89ab |
| 63 | Exemplar: native notes app (same `rsx!`) | feat | `examples/desktop-notes`: list/create/edit/delete notes, JSON store, headless render + 2-frame smoke. Signals, search, Xvfb interaction smoke and screenshot artifact followed in M4.1 (sprints 71-72: `artifacts/m4/notes-screenshot.png`, `artifacts/m4/evidence.md`) | ✅ Complete, commit c3585ec |
| 64 | M4 close | docs | ADR D-21, README native section + run instructions, PLAN-M4 complete, reports 56-64 green, Docker evidence recorded | ✅ Complete, commit ba8701c |

## Environment constraints (VM)

- User `hermes` uid 10000 has no sudo; native builds/tests run in Docker image
  `ayas-m4-env:latest` via `tools/m4-vm/m4-docker.sh` (detached execution because
  attached Docker commands are killed after ~0.5 s when blocking; tar + docker cp
  staging; optional `--xvfb`).
- Adapter is CPU-only llvmpipe/lavapipe Mesa 25.0.7; rendering is correct but slow.
  No hardware GPU or real display; winit window smoke relies on Xvfb.

## Out of scope for M4

- Android/iOS (M5), vello compute rasterizer as an alternative backend (seam only if
  cheap), hot-patching native code, HDR, accessibility on mobile.
