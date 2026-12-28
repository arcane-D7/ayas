# Sprint 55: P0 M3.7 close, facade fix and dev reload readiness

## Sprint Metadata

| Field | Value |
| --- | --- |
| **Sprint Name** | Close pre-M4 work |
| **Sprint Goal** | Make `persisted_signal` usable from one import in SSR and wasm builds, fix the dev view-edit reload race found in browser verification, ship the M4 VM Docker recipe in `tools/m4-vm/`, and close M3.7 documentation with gate evidence |
| **Duration Estimate** | ~0.5 day |
| **Priority** | P0 |
| **Sprint Type** | Fix / Docs |
| **Primary Owner** | Hermes orchestrator (implementation by subagent batch, docs by orchestrator) |
| **Source** | M3.7 exit; browser verification of sprint 51+53 found the SSR facade gap and reload race |
| **Depends On** | Sprints 51-54; VM Docker env verified |
| **Status** | ✅ Complete, commit 56ec5bc |

## ⚠️ MANDATORY COMPLETION REQUIREMENT

> **MANDATORY: 100% of the tickets in this sprint MUST be completed. The sprint will NOT be accepted as delivered if any ticket is incomplete.**

## Health Check Commands

`cargo xtask ci` with twelve gates. Checkpoint artifact: `artifacts/m37/sprint-55.json`.

## Tickets

### S55-001: `persisted_signal` available in SSR and wasm builds

| Field | Value |
| --- | --- |
| **Ticket ID** | S55-001 |
| **Title** | Facade `ayas::persisted_signal` / `ayas::clear_persisted` work with default `ssr` feature (native stub returning `signal(default)`) and with `dom` (wasm sessionStorage); export in prelude; tests |
| **Priority** | P0 |
| **Type** | Fix |
| **Effective Effort** | S |
| **Source Finding** | Browser verification: islands using `ayas::dom::persisted_signal` failed to compile in SSR build (`feature dom` off) |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `ayas` crate exposes `persisted_signal<T: Clone + serde::Serialize + serde::de::DeserializeOwned + 'static>(key, default) -> Signal<T>` and `clear_persisted(key)` at the crate root and in `prelude` for both builds: with `dom` feature forwards to `ayas_render_dom::persist`; with `ssr` and no `dom` returns `signal(default)` / no-op. Signatures and docs identical; no `feature = "dom"` requirement at call sites.
- [x] An island function can call `persisted_signal("draft", String::new())` unconditionally and compile in the SSR server build and the wasm islands build (add a compile test/example or extend an existing template test; do not change templates unless needed).
- [x] Unit test in `ayas` (ssr build) confirms native stub returns a working signal (set/get) and clear_persisted does not panic.
- [x] `ayas::dom::persisted_signal` remains available for existing callers; docs (`crates/ayas-render-dom/src/persist.rs`, `crates/ayas-mcp/docs/agent.md` if it mentions the path) point to `ayas::persisted_signal`.

### S55-002: Dev view-edit reload waits for the restarted app

| Field | Value |
| --- | --- |
| **Ticket ID** | S55-002 |
| **Title** | `ayas-dev` view/server rebuild: broadcast HMR reload only after the new app answers HTTP (bounded readiness wait), avoid duplicate rebuild loops for a single edit; unit/gate evidence |
| **Priority** | P0 |
| **Type** | Fix |
| **Effective Effort** | M |
| **Source Finding** | Browser verification: editing a view triggered rebuild, reload hit ERR_CONNECTION_REFUSED while the app was down; dev log showed two rebuilds for one edit |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] Inspect `ayas-dev/src/dev.rs`/`hmr.rs`/`watcher.rs`: after a view/server rebuild, wait until the app process answers a TCP/HTTP probe on the dev address (e.g. connect with 50 ms polls up to ~3 s) before broadcasting the reload message; if the app exits or the wait times out, keep the overlay/error path and do not broadcast a reload that lands on a dead port. CSS fast path unchanged. HEAD_STATUS? keep protocol unchanged except timing.
- [x] Diagnose and stop duplicate rebuild triggers for a single edit in a fresh project (the scratch run logged a second `change detected` for the same app files right after the rebuild; check watcher ignore rules for `.ayas/`/generated writes and the reload/restart code that might touch app mtimes; only touch source writes). If the duplicate comes from initial watcher startup, dedupe within the debounce/canonical-path set.
- [x] Tests: unit test for the readiness wait helper (closed port waits then succeeds when a listener starts; timeout returns false; process exit returns false) using std TcpListener; existing watcher/HMR tests stay green; CLI gate stays green (`cargo xtask ci --report /tmp/sprint-55-retry.json` in the subagent).
- [x] Document the reload rule in `ayas-dev` docs/comments.

### S55-003: M4 VM Docker recipe in the repo

| Field | Value |
| --- | --- |
| **Ticket ID** | S55-003 |
| **Title** | Copy the verified VM environment (`Dockerfile`, `m4-docker.sh`, probe source or a minimal probe crate, README) into `tools/m4-vm/` with usage for build/test/headless window runs |
| **Priority** | P0 |
| **Type** | DevOps / Docs |
| **Effective Effort** | S |
| **Source Finding** | VM has no sudo; Docker image `ayas-m4-env` verified with llvmpipe wgpu device + Xvfb |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `tools/m4-vm/Dockerfile` matches the verified image (Debian trixie, Rust 1.99.0, Xvfb, mesa-vulkan-drivers/lavapipe, X11/Wayland/xkbcommon/fontconfig/dbus/at-spi dev packages, probe copy) and `tools/m4-vm/m4-docker.sh` is the detached-execution helper (creates a detached container, stages the workspace with tar + `docker cp`, optional `--xvfb`, runs the command detached writing output/rc to files, prints output, removes the container). Paths must not depend on `/opt/data/cache/scratch`.
- [x] `tools/m4-vm/README.md`: why Docker (host user uid 10000 has no sudo), Docker attach quirk (attached run/exec killed after ~0.5 s; detached + marker polling), verified facts (image ID, wgpu probe llvmpipe Mesa 25.0.7 device+queue, Xvfb 1280x800), exact commands (`./m4-docker.sh cargo --version`, `./m4-docker.sh --xvfb sh -c 'xdpyinfo | head -3'`, build/test usage with CARGO_TARGET_DIR volume, caveats CPU-only rendering and no full winit window test yet).
- [x] Script chmod +x; run `tools/m4-vm/m4-docker.sh cargo --version` from the repo and confirm it still works (helper uses its own repo root path). Do not include secrets or huge files (no probe target/tarballs).

### S55-004: M3.7 close docs and final gate

| Field | Value |
| --- | --- |
| **Ticket ID** | S55-004 |
| **Title** | Orchestrator: ADR D-20, README M3.7 section and limits, PLAN-M3.7 statuses, CHANGELOG, final gate `artifacts/m37/sprint-55.json`, push |
| **Priority** | P0 |
| **Type** | Docs / DevOps |
| **Effective Effort** | XS |
| **Source Finding** | PLAN-M3.7 exit criterion |
| **Status** | ✅ Complete |

#### Acceptance Criteria

- [x] `docs/decisions.md` D-20 records: event payload contract, native Style lowering contract, persisted island state semantics, async PPR API/contract (PprPage, Send HTML holes, timeout/error), dev reload readiness, Docker VM environment.
- [x] README: M3.7 section with the four capabilities and limits (server hot state and worker compute offload remain out), link PLAN-M3.7 and tools/m4-vm; PLAN-M3.7 rows 51-55 carry hashes; CHANGELOG entries.
- [x] `cargo xtask ci --report artifacts/m37/sprint-55.json` green; reports 51-55 all ok; `cargo nextest run --workspace` count recorded; clean tree pushed.

## Sprint Commit Message

```bash
git add -A
git commit -m "fix(dev): SSR-safe persisted signal, reload readiness and M4 VM recipe (p0)

- S55-001: persisted_signal in SSR and wasm builds
- S55-002: dev reload waits for the restarted app
- S55-003: tools/m4-vm Docker environment recipe
- S55-004: M3.7 close docs and gate"
```
