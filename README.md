# Ayas

A Rust full-stack framework that renders one view tree on the web, on desktop and on mobile. Ayas serves HTML on the server, patches the DOM through WASM, and draws natively on the GPU, with routing, API routes, server functions and caching in the same project.

Status: M0 to M4.1 complete (web, DX, reactive fibers and native desktop). `cargo xtask ci` is green (12 gates) on Linux, Windows and macOS (arm64 and x64) GitHub runners, and CI also runs the GPU pixel tests plus the `window_smoke` and `notes_smoke` desktop smokes on all four; the todo template runs with
PPR, HMR, error overlay, disk doctor, CAS cache and the read-only agent surface. M5
(mobile) is complete: Android host, text and IME, platform services and
accessibility with the `examples/android-demo` APK, plus the iOS UIKit/Metal host and
`examples/ios-demo` verified in the iOS Simulator on hosted macOS CI. M5.1 (API parity
and pre-M6 hardening) is open with the gap matrix in `docs/api-parity.md`; see
`sprint-planning/PLAN-M5.md`, `sprint-planning/PLAN-M4.md`,
`sprint-planning/PLAN-M3.7.md`, `sprint-planning/PLAN-M3.6.md`,
`sprint-planning/PLAN-M3.5.md`, `sprint-planning/PLAN-M3.md`, `sprint-planning/PLAN.md`
and `docs/PRD.md` section 12.

## Quick start (M3)

```bash
cargo build -p ayas-cli
./target/debug/ayas new todo --template todo
cd todo
../target/debug/ayas dev    # or put target/debug on your PATH
```

`ayas dev` prints the URL and HMR port, writes `.ayas/dev/lock`, serves the app, hot
swaps CSS (`style.css` regeneration, no restart), shows an HTML error overlay on compile
errors and restores the app when the file is fixed. Agent helpers:

```bash
ayas agent init     # managed AGENTS.md block + .mcp.json entry (ayas mcp)
ayas agent status   # dev lock + token state + audit count
ayas agent log      # tool-call audit log
ayas doctor --json  # disk categories, top crates, cache and budget warnings
ayas clean --all    # or --older-than 7d / --cache
ayas docs overview  # bundled docs; ayas explain E0308 for diagnostics
```

The dev server exposes a loopback-only MCP endpoint at `/__ayas/mcp` (bearer token in
`.ayas/agent/token`, mode 0600, Host/Origin checks, no CORS) and `ayas mcp` is the stdio
bridge that discovers it through `.ayas/dev/lock` and forwards `ayas_call`.

M3 ships: PPR (`pub const PPR: bool = true;`, `<Suspense fallback={..}>`, shell export in
`.ayas/static`, streamed hole swap chunks); `ayas-dev` with `notify` watcher, HMR
WebSocket + browser client, CSS hot swap, reload broadcasts, error overlay from rustc
JSON diagnostics, `ayas doctor`, `ayas clean`, `ayas build --report json`; content
addressed cache in `~/.ayas/cache` for CSS and islands with quota pruning; `ayas-mcp`
(read-only tools: get_errors, get_compilation_issues, compile_route, get_routes,
get_logs, get_project_metadata, get_component_catalog, get_design_tokens, get_cache_state,
get_request_insights; audit JSONL); `ayas agent init|status|log|off`, `ayas mcp`,
`ayas docs`, `ayas explain`.

Measured on the VM (2026-12-28): fresh `ayas new hello && ayas build` 66 s, target
285 MB, `ayas doctor` total 294 MB (budget 1536 MB); CSS HMR round trip 85 ms; error
overlay 301 ms, app restored 910 ms; second hello build `cache: css hit + islands hit`;
CLI gate confirms MCP routes and `get_errors` during the overlay.

M3.5 hardening (sprints 39-44, `sprint-planning/PLAN-M3.5.md`) closed the audit findings:
exclusive dev-run owner lock with run-scoped cleanup; fail-closed CSPRNG tokens (no
timestamp/pid fallback); exact MCP Host/Origin checks, 1 MiB body limit, immediate token
revocation/rotation and audit-failure resilience; `ayas clean` failure reporting, explicit
scope and symlink safety; CAS quota pruned on every store; HEAD body suppression on every
path; page cache keyed by path + raw query with path revalidation clearing variants;
strict `ayas.toml` typing and budget validation; transactional `ayas agent init`;
design tokens read the configured CSS path; and live dev request insights (bounded
per-server ring at `GET /__ayas/insights`, captured as method/path/status/duration only,
fetched by the MCP `get_request_insights` tool).

M3.6 reactive fibers (sprints 45-50, `sprint-planning/PLAN-M3.6.md`, ADR D-19):
`ayas-fiber` explicit runtime with fiber owner scopes (dispose kills signals, memos,
effects and child fibers); `SharedSignal<T>` (`Send + Sync`) + `BoundSignal<T>` with
coalesced waker wakeups so effects from other Rust threads run on the owner thread;
`Executor` (immediate default, queued deferred flush), native `ThreadPool` for `Send`
compute and `ayas_render_dom::executor::WebExecutor` (wasm microtask adapter keeping
DOM on the document thread); `ayas-reactive` is now a compatibility shim over the
fiber thread runtime; island hydration runs in a fiber (`ayas::dom::hydrate_island`).
DOM commits are fine-grained: attribute and text bindings skip equal writes and
update text nodes in place; keyed children (`data-ay-key`, `.key(..)`) reconcile in
place (insert one node for a new key, remove one for a missing key, move existing
nodes with `insert_before`, zero structural DOM writes for an unchanged rebuild);
removed subtrees dispose fibers and listeners; event handlers batch their signal
writes so one click flushes effects once. Measured in the counting-DOM tests: list
[A,B,C] -> [C,A,D] creates 1 element and removes 1, update one label = 1 `set_text`,
unchanged rebuild = 0 structural writes, two signal writes in one click = 1 effect run.

M3.7 pre-M4 contracts (sprints 51-55, `sprint-planning/PLAN-M3.7.md`, ADR D-20):
typed event payloads (`EventPayload` input, key with modifiers, pointer, focus,
composition; `Dom` listeners receive `&Event`; wasm fills them from web-sys events);
native style lowering (`StyleEngine::compile_native` -> `ayas_style::native::Style` for
spacing, colors (hex/rgb/oklch/theme vars), radius, typography and flex basics, with
unknown/unsupported diagnostics); opt-in persisted island signals (`ayas::persisted_signal`
on sessionStorage, survives HMR reloads within the tab, native stub in SSR builds);
async PPR data holes (`Router::page_ppr_async`, `PprPage` + `AsyncHole` Send HTML
futures, shell first, concurrent swap chunks, per-hole timeout and escaped error
fragments); dev view-reload waits for the restarted app and the watcher no longer
duplicates rebuilds; `tools/m4-vm/` carries the verified Docker image and helper for
running M4 native headlessly on the VM (wgpu llvmpipe device+queue, Xvfb 1280x800).

M4 native (sprints 56-64, `sprint-planning/PLAN-M4.md`, ADR D-21):
`ayas-platform` capabilities; `ayas-scene` (Node + native classes -> taffy 0.17 layout,
parley 0.14 shaped text with DejaVu font catalog, display list with stable hash and
damage diff, a11y tree, hit testing, focus order); `ayas-gpu` (wgpu 31 headless and
surface contexts, rounded-rect SDF with borders, swash glyph atlas + text, shadows,
cached offscreen layers, image blits, format-aware renderer, RGBA checksum);
`ayas-desktop` (winit 0.30 host, `DesktopApp` callbacks, winit events -> `EventPayload`,
hit-tested dispatch, focus traversal and activation, AccessKit 0.25 adapter, `TextEdit`
with selection and IME); exemplar `examples/desktop-notes` using the same `rsx!` with a
JSON store. Verified in Docker (`tools/m4-vm/m4-docker.sh`, llvmpipe Vulkan, Xvfb):
GPU pixel tests for rects/clips/alpha/text/shadows/images/layers with checksums,
`window_smoke` presenting 2 frames, `notes_smoke` presenting 2 frames (a11y tree 16
nodes, RGBA checksum d7a2d77d6ea03ef5).

M4.1 completion (sprints 65-72, `sprint-planning/PLAN-M4.1.md`, ADR D-22,
`artifacts/m4/evidence.md`): real `DesktopPlatform` (arboard clipboard, validated
`open_url`, `notify-send`, raw window handle, theme mode) handed to apps via
`on_platform`; `ShortcutMap` + `on_shortcut`; AccessKit `SetValue` via
`on_node_value`; decoration overlay (`on_layout` + `decorations`) with focus ring,
caret and selection from shared shaping metrics, clipboard copy/cut/paste; wheel
scrolling (`EventPayload::Scroll`, `overflow-y-auto`, clipped/shifted paint, hit
test and a11y, scroll-into-view); menu bar model with absolute dropdown panels
(`absolute`/`relative` insets); damage-driven redraw in the host (persistent frame,
`diff_in`, `render_damage`, `blit_frame`, `on_frame_stats`) with scene `Layer`
caching; scene fixes found by visual review (input value text, border ring,
text style inheritance, row default flex, modifier keys ignored); the notes
exemplar is a runnable `notes` binary with signal-backed search, responsive
sidebar, File/Edit menus and proven Xvfb interaction (xdotool + xwd PNG,
`artifacts/m4/notes-screenshot.png`). Run the notes app with
`tools/m4-vm/m4-docker.sh --xvfb sh -c 'cd /work/ayas && cargo run -p desktop-notes'`
(needs the Docker environment on this VM; a real desktop session with a GPU works
directly with `cargo run -p desktop-notes`). Cross-target compile proof:
`tools/m4-vm/cross-check.sh` (`cargo check` for `ayas-desktop` and `desktop-notes`
on x86_64-pc-windows-gnu and aarch64-apple-darwin). winit now builds with X11 and
Wayland.

M5 Android (sprints 73-78, `sprint-planning/PLAN-M5.md`, ADR D-24,
`artifacts/m5/`): `ayas-native` (L2, shared with desktop) holds focus, text edit,
shortcuts, menus, overlay, accessibility mapping and damage/render helpers;
`ayas-android` (L3) is a NativeActivity + wgpu host built on `android-activity 0.6.2`
and `ndk 0.9`. It handles lifecycle events, density scaling (`DisplayList::scaled`
plus `PixelSize` render targets), touch hit testing with click synthesis, focus,
damage-driven redraw with `RenderStats` logs, `TextEdit` field input (soft keyboard
show/hide with editor info, hardware keys, IME text/composition/action events, caret
and selection decorations) and platform services over JNI (`jni 0.21`): safe area
from window insets and content rect, clipboard, Toast notify, validated `open_url`,
haptics, runtime permission helpers and back handling (`NativeApp::on_back`);
accessibility publishes the scene tree through `accesskit_android 0.10`
(`embedded-dex`). `examples/android-demo` is a native `rsx!` list app (field, Add,
togglable rows, `state.json` via serde) packaged without Gradle by
`tools/android/build-apk.sh` (SDK 34, NDK r27c, container bridge for aapt2/zipalign
and host JRE apksigner). `tools/android/redroid-smoke.sh` drives the demo on
redroid15 (Android 15 arm64, 720x1280 @ 320 dpi, software Vulkan SwiftShader),
types and taps through adb, asserts `state.json` after every step and writes
screenshots and logs (`artifacts/m5/android-demo-start.png`,
`android-demo-done.png`, `android-demo-run1.log`, `android-demo-run2.log`). The
hosted `android` CI job runs Android-target clippy, builds the demo APK with the
runner SDK 34 / NDK r27c, verifies the signature and uploads artifact
`android-demo-apk` (runtime proof stays on redroid15). Earlier Android slices are in
`artifacts/m5/android-window.png`, `android-host-*.png`, `android-ime-*.png`,
`android-platform.png` and `android-a11y.xml`. Android limits:
verified on redroid15 software Vulkan, not on hardware GPUs; `open_url`
needs an activity handler (WebView shell on redroid); the smoke `services` counter
resets on relaunch; the VM has no KVM, so emulator runtime is not in hosted CI.

M5 iOS (sprints 80-82, `sprint-planning/PLAN-M5.md`, ADR D-26, `artifacts/m5/`):
`ayas-ios` (L3) is a UIKit host over `ayas-native` built with `objc2 0.5.3`
(`AppDelegate` and `IosView` with `CAMetalLayer`, `UIApplicationMain` through
`run_main(argc, argv, app)`), a wgpu Metal surface (`UiKitWindowHandle`), a
`CADisplayLink` loop rendering dirty frames plus a settle frame through the shared
`render_surface`, touches with hit testing/focus/click synthesis, hardware key
events into `TextEdit`, `IosPlatform` (safe area from `safeAreaInsets`, theme,
clipboard, validated `open_url`) and an `accesskit_ios 0.3` `SubclassingAdapter`
tree. `examples/ios-demo` is an `rsx!` app packaged as a staticlib linked with a thin
ObjC `main.m` by `tools/ios/build-sim-app.sh`; `tools/ios/run-sim-app.sh` boots an
iPhone simulator, installs, launches with `--console-pty`, waits for
`ios_demo: ready frames=2` and screenshots. The hosted `ios` CI job on
`macos-latest` runs the target clippy/checks, builds and launches the app and uploads
`ios-demo-evidence`; `artifacts/m5/ios-window.png` and `ios-run.log` hold the
runtime proof (`ios_frame: frame=1 full_redraw=true rects=4 text_glyphs=51`, safe
area `top=62 right=0 bottom=34 left=0`). GPU notes: the simulator needs
`adapter.limits()` and a vendored `wgpu-hal` patch (`vendor/wgpu-hal`) that skips the
indirect command buffer probe on `MTLSimDevice`. iOS limits: runtime proof is the
simulator on hosted macOS runners, not a hardware iPhone; software keyboard /
`UITextInput` IME, notifications and a back gesture are not implemented (hardware
keys only); no scene manifest (legacy AppDelegate window lifecycle); only the first
touch pointer.

Limits carried out of M3 (see `sprint-planning/PLAN-M3.md`): handlers stay synchronous and
the default sync PPR (`page_ppr`) evaluates holes eagerly before the streamed chunks are
sent; `page_ppr_async` streams holes after the shell and file-route templates still use
the sync path. View edits reload the page after an islands rebuild instead of keeping
signal state; server code restarts the app process; MCP is loopback-only HTTP + stdio in
v1; the full AYAS diagnostic code catalog is partial; island state across HMR reloads
is opt-in (`persisted_signal`); server hot state, web worker compute offload and wasm
threads remain future work (D-19, D-20), tracked in PLAN-M5.1 before the 1.0 API freeze. Native limits: the VM has no hardware GPU
(llvmpipe software Vulkan only); Windows and macOS runtime proof comes from the
Windows 11 PC and from GitHub-hosted runners (D3D12 Basic Render Driver, Apple
Paravirtual Metal), not from a hardware-GPU run on this VM; Wayland is compiled in but the Xvfb verification runs on
X11; border strokes are four straight strips, so rounded corners are approximate; no
blur shadows beyond the SDF approximation, no native animation timeline and no HDR;
AccessKit needs an AT-SPI D-Bus session to be active (degrades gracefully otherwise);
scrolling is vertical only and has no scrollbar and no inertial scroll; `open_url` and
`notify` shell out to `xdg-open`/`notify-send` on the host; IME preedit is stored but
not painted.

M2 features remain: `app/**/route.rs` API routes, `#[controller]` + `#[openapi]`,
middleware, SSE/WS, `ayas-cache`, ISR pages, `ayas-primitives` v0 (Dialog, Menu, Tabs,
Tooltip, Disclosure), hello/blog/todo templates and the M1 islands/server functions/SSG.

Prerequisites for islands: `rustup target add wasm32-unknown-unknown` and the
`wasm-bindgen` CLI 0.2.131 (`cargo install wasm-bindgen-cli --version 0.2.131 --locked`
or the prebuilt release).

## What it should do

- **One component tree, three renderers.** `rsx!` is a JSX-like macro that mirrors the HTML element and attribute API, ARIA included. The same tree renders to a server HTML stream, a WASM DOM patcher or a GPU scene (wgpu, taffy, parley, accesskit).
- **Server included.** File-based routes, page and API modules, `#[server]` functions, controllers, SSE and WebSocket, and tagged caching. axum sits behind the `ayas-server` façade.
- **Styling.** A Rust engine compatible with the Tailwind CSS v4 syntax (`@theme`, `@utility`, `@custom-variant`), plus Rust plugins for what the CSS surface cannot express.
- **Build system.** Content-addressed global cache, a disk budget per project, fast incremental rebuilds and HMR.
- **Accessibility from day one.** Element roles and ARIA attributes come from one generated schema; native targets feed AccessKit.

## Docs

- [docs/PRD.md](docs/PRD.md): product requirements, architecture, budgets, roadmap.
- [docs/architecture-review-01.md](docs/architecture-review-01.md): review after the owner decisions, architecture v1.1, M0 plan.
- [docs/decisions.md](docs/decisions.md): decision log.
- [docs/dev-charter.md](docs/dev-charter.md): development rules and CI gates.
- [sprint-planning/PLAN.md](sprint-planning/PLAN.md): M0 program plan, sprint index and sprint docs.
- [sprint-planning/PLAN-M1.md](sprint-planning/PLAN-M1.md): M1 program plan, sprint status and exit criteria.
- [sprint-planning/PLAN-M2.md](sprint-planning/PLAN-M2.md): M2 program plan, sprint status and exit criteria.
- [sprint-planning/PLAN-M3.md](sprint-planning/PLAN-M3.md): M3 program plan, sprint status and exit criteria.
- [sprint-planning/PLAN-M3.5.md](sprint-planning/PLAN-M3.5.md): M3.5 hardening plan (audit fixes before M4).
- [sprint-planning/PLAN-M3.6.md](sprint-planning/PLAN-M3.6.md): M3.6 reactive fibers, shared state and web executor.
- [sprint-planning/PLAN-M3.7.md](sprint-planning/PLAN-M3.7.md): M3.7 pre-M4 contracts (events, native style, persisted state, async PPR).
- [tools/m4-vm/README.md](tools/m4-vm/README.md): Docker environment for M4 native on this VM (Xvfb + lavapipe).
- [sprint-planning/PLAN-M4.md](sprint-planning/PLAN-M4.md): M4 native plan (scene, gpu, desktop, notes exemplar).
- [sprint-planning/PLAN-M5.md](sprint-planning/PLAN-M5.md): M5 mobile plan (Android host, text/IME, services/a11y, demo, then iOS).
- [tools/android/README.md](tools/android/README.md): Android SDK/NDK build, APK packaging and redroid helpers.
- [tools/ios/README.md](tools/ios/README.md): iOS Simulator build, packaging, run helper and CI evidence.
- [sprint-planning/PLAN-M5.1.md](sprint-planning/PLAN-M5.1.md): API parity and pre-M6 hardening plan (sprints 83-102).
- [docs/api-parity.md](docs/api-parity.md): capability x platform parity matrix and API freeze gate.
- [CONTRIBUTING.md](CONTRIBUTING.md): dev setup, gate command, commit rules.
- [SECURITY.md](SECURITY.md): private vulnerability reporting.
- [CHANGELOG.md](CHANGELOG.md): notable changes, Keep a Changelog format.

## Licence

MIT OR Apache-2.0.
