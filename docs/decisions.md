# Ayas: Decision Log

Status legend: **Accepted** (owner or architecture), **Proposed** (needs owner), **Superseded**.

| ID | Decision | Status | Date |
|---|---|---|---|
| D-01 | Names: binary `ayas`, crate `ayas-cli`, repo `arcane-D7/ayas`, crates `ayas-*` in one monorepo | Accepted | 2026-12-27 |
| D-02 | View syntax: JSX-like `rsx` (angle brackets, HTML API mirror), optional `.rsx` files | Accepted | 2026-12-27 |
| D-03 | Server: axum 0.8 + tower + hyper 1 behind the `ayas-server` façade | Accepted | 2026-12-27 |
| D-04 | Styling: own Tailwind-v4-compatible engine + plugin entry points | Accepted | 2026-12-27 |
| D-05 | Wire codecs: JSON by default, pluggable; config in TOML (no YAML on the wire) | Accepted | 2026-12-27 |
| D-06 | Cache: local CAS + semantic (Merkle) manifests, global cross-project store | Accepted | 2026-12-27 |
| D-07 | Renderer: bespoke, assembled from wgpu/taffy/parley/accesskit + vello as first rasterizer | Accepted | 2026-12-27 |
| D-08 | Accessibility is part of the MVP | Accepted | 2026-12-27 |
| D-09 | Licence: MIT OR Apache-2.0 (dual, no CLA) | Accepted | 2026-12-27 |
| D-10 | Monorepo + development charter (≤600 lines/file, DRY, SOLID, isolation) | Accepted | 2026-12-27 |
| D-11 | Script/DSL layer out of v1; future `ayas-script` crate in this repo | Accepted | 2026-12-27 |
| D-12 | Toolchain: stable Rust pinned by `rust-toolchain.toml`; MSRV = current minus 2 releases | Accepted | 2026-12-27 |
| D-13 | Rust edition 2024; workspace version 0.x (single version line) | Accepted | 2026-12-27 |
| D-14 | 600-line rule applies to hand-written source; generated files are marked and exempt | Accepted | 2026-12-27 |
| D-15 | UI components: contracts and bare-bone primitives only (no default styles); recipes are copied source | Accepted | 2026-12-27 |
| D-16 | Project layout: `app/` router tree with `_private` folders, `components/ui/`, `ayas.toml`, `.ayas/` generated | Accepted | 2026-12-27 |
| D-17 | Agent surface: loopback MCP in dev with token and audit log, `ayas mcp` stdio bridge, managed `AGENTS.md` | Accepted | 2026-12-27 |
| D-18 | M0 defaults: HTML event names (`onclick`), inline `style` escape hatch, `ayas-reactive` as its own crate, i18n out of v1, telemetry opt-in | Accepted | 2026-12-27 |

---

## D-01: Names, binary and repository

- Binary: **`ayas`** (the CLI crate is `ayas-cli`; package name `ayas-cli`, `[[bin]] name = "ayas"`).
- Library façade crate: **`ayas`**; everything else `ayas-<role>`.
- Repository: **`arcane-D7/ayas`** (public), default branch `main`.
- crates.io: the planned names were **free on 2026-12-27** (`ayas`, `ayas-cli`, `ayas-elements`,
  `ayas-reactive`, `ayas-core`, `ayas-macros`, `ayas-router`, `ayas-render-ssr`,
  `ayas-render-dom`, `ayas-scene`, `ayas-gpu`, `ayas-style`, `ayas-primitives`,
  `ayas-server`, `ayas-mcp`, `ayas-cache`, `ayas-assets`, `ayas-build`, `ayas-dev`,
  `ayas-platform`, `ayas-desktop`, `ayas-android`, `ayas-ios`, `ayas-edge`,
  `ayas-test-support`, `ayas-script`; 26 names, all in `tools/reserve-crates.sh`).
  `ayas-render-gpu` from the first draft was split into `ayas-scene` + `ayas-gpu` (review §4.1).
  ⚠️ **Reservation is pending**: crates.io has no reservation API: a name is taken only by
  publishing. Needs a crates.io API token (`cargo login`), then run
  `tools/reserve-crates.sh` (publishes 0.0.1 placeholders for all `ayas-*` names).

## D-02: View syntax: RSX

Owner's direction: a React-like surface, mirroring the HTML API (elements, attributes,
`aria-*`, `role`, standard events) because that API is mature, known, accessible and already
has a cross-platform semantic mapping.

- Surface: `rsx! { <div class="card" onclick={...}> ... </div> }`, angle brackets like
  JSX/Yew `html!`, attributes `name="literal"` or `name={expr}`, children are elements,
  `{expr}` nodes or quoted text; components are `<Counter />`; fragments `<>…</>`.
- The element/attribute schema is data (`ayas-elements`), not hand-written per element:
  unknown element or attribute = compile error, with the nearest valid name.
- ARIA is first-class: `role` and `aria-*` are part of the same schema; implicit roles are
  derived from element names.
- `.rsx`: an optional file form (`ayas::rsx_file!("ui/card.rsx")`); the same parser handles
  both. Default in docs = inline `rsx!{}` (keeps rustfmt / rust-analyzer / spans perfect).
- Rejected: Leptos-style `view!` (Rust-`if`/`for` inside markup, no HTML vocabulary at the
  syntax level), fine, but it does not give the "HTML API mirror" the owner wants.

## D-03: Server stack

- `axum 0.8` on `tower`/`hyper 1`, hidden behind `ayas-server`'s own façade: public API never
  names axum types (the `http` crate's vocabulary types are re-exported as `ayas::http`).
- Rationale: axum is within a few % of actix-web on plain HTTP (actix leads raw throughput,
  axum is simpler and more memory-stable in mixed workloads), and its tower ecosystem gives
  correctness (timeouts, limits, tracing) without a custom HTTP stack.
- Constraint (owner): lowest hardware cost per request + stability. Therefore: minimal tokio
  features, `Bytes` zero-copy bodies, pre-compressed static assets, no per-request String
  churn on the hot path, `worker_threads = min(cores, 8)` default.

## D-04: Styling engine

- Own engine, Tailwind **v4-compatible** surface: `@theme`, `@utility`, `@custom-variant`,
  `@apply`, `@import "tailwindcss"` (preflight). Cascade/parsing via `lightningcss`-class
  machinery; **no JS plugin host** (`@plugin "pkg"` of legacy JS plugins is out of v1, warned).
- Extension points (owner's requirement):
  1. CSS-level: the standard v4 directives above: already a plugin format;
  2. Rust-level: `trait StylePlugin` (theme, utilities, variants) registered in `ayas.toml`
     for behaviour the CSS surface cannot express (e.g. native-only style mappings).
- Contract tests compare our output with the official Tailwind v4 CLI on fixture sets
  (the CLI is an oracle in CI only, never shipped).

## D-05: Codecs

- Server-function wire default: **JSON** (`serde_json`): stable, debuggable, cross-language.
- Pluggable per function: `postcard` / `bincode` / `cbor` for hot paths. Content negotiation
  stays simple: the codec is fixed at build time for both ends (same crate).
- Config files: **TOML** (`ayas.toml`). YAML is not used for config or wire (slow, ambiguous).

## D-06: Cache

Owner: whatever is fastest and most compact; explore local KV + semantic trees; a **global
cache shared across projects for external libs** to cut multi-project disk usage.

- `ayas-cache` = content-addressed blob store (BLAKE3) + semantic manifests
  (`Manifest = inputs ⨯ deps ⨯ toolchain → output`) stored in a SQLite index (WAL).
- Global root `~/.ayas/cache` shared by all projects, LRU by `last_used`, quota.
- Materialisation into project targets: hardlink, else reflink (FICLONE), else copy.
- Compression: zstd for blobs > 4 KiB.
- Rust dependencies across projects: first via `sccache` (`RUSTC_WRAPPER`, `SCCACHE_DIR`
  pointed at the global store): an implemented, proven rustc wrapper; the own
  `ayas-rustc` wrapper is deferred until Cargo's cross-workspace cache (2026 goal) lands.
- `ayas doctor` reports: bytes by category, dedupe ratio, top crates, suggestion.

## D-07: Renderer

Owner: prefer a bespoke renderer; use existing parts as base, fine-tune for 100% integration.

- Layer split: `ayas-scene` (runtime-agnostic: style → taffy layout → display list → diff,
  headless tests) + `ayas-gpu` (wgpu 31 backend: pipelines, glyph atlas, layers, frame
  pacing). `vello 0.12` is the first rasterizer behind a `trait Rasterizer`, not the identity
  of the renderer.
- Text: `parley 0.14` (shaping) + own glyph atlas; layout `taffy 0.17`.
- Fallback chain: vello (compute) → vello_hybrid (GLES) → vello_cpu.
- Accessibility: `accesskit` adapters (desktop/android/ios) fed from the same element schema.

## D-08: Accessibility in the MVP

- The a11y tree is a first-class output of every renderer, not an afterthought:
  - elements carry `role` + `aria-*` in the schema (`ayas-elements`, generated from
    WHATWG HTML + WAI-ARIA/Core-AAM tables);
  - DOM renderer: real HTML = native a11y (nothing extra);
  - GPU renderers: `accesskit` node tree built from `ayas-core::a11y`;
  - tests: golden snapshot of the a11y tree per component (`insta`), plus a lint that
    interactive elements need an accessible name.

## D-09: Licence

- **MIT OR Apache-2.0** dual (crates use SPDX `MIT OR Apache-2.0`); `LICENSE-MIT` and
  `LICENSE-APACHE` at repo root; contributions under the same terms (no CLA).

## D-10: Monorepo and development charter

- Everything in `arcane-D7/ayas`: crates, examples, templates, docs, xtask, schema tools.
- Rules in `docs/dev-charter.md`: file ≤600 lines (hand-written), function ≤60 lines,
  dependency-law (layered DAG, checked by xtask), errors (thiserror, no panic in lib code),
  `unsafe` only in adapter crates, docs on every public item, tests required, no circular
  deps, single-source-of-truth for schemas.

## D-11: Script/DSL layer

- Out of v1. If it comes back it will be `ayas-script` inside this repo (same release train),
  and it will not sit on the hot path (events/glue only, as decided earlier).

## D-12: Toolchain and MSRV

- Stable Rust, pinned via `rust-toolchain.toml`; MSRV = stable minus 2 releases; no nightly
  features in shipped code (nightly only in optional benchmarks/cache experiments).

## D-13: Edition and versioning

- Rust 2024 edition. Workspace starts at `0.1.0-dev`; while pre-1.0, pub API may break on
  minor releases with a `CHANGELOG.md` entry; `cargo-release`-compatible single version line.

## D-14: 600-line rule scope

- Applies to hand-written source files (`.rs`, `.css`, `.toml` in crates). Generated files
  (schema tables) carry a `@generated` header and are exempt; docs aim for the same limit.

## D-15: UI components: contracts and bare-bone primitives

- No styled component library ships with the framework. A contract is the typed API and
  the a11y wiring of a component family; a primitive is its headless implementation.
- New crate `ayas-primitives` (layer L1, deps: core, elements, reactive): Dialog, Popover,
  Menu, Tabs, Tooltip, Accordion, Disclosure, Select, Checkbox, Switch, RadioGroup, Slider
  and Toast. Behaviour and accessibility only; zero CSS, zero classes.
- Styling hooks are data attributes (`data-state`, `data-disabled`, `data-side`,
  `data-align`) plus `aria-*` state, so Tailwind v4 arbitrary variants apply. Internal
  DOM structure and class names are not part of the contract.
- Visual recipes (`button`, `dialog`, `form-field`) are source copied into the app by
  `ayas add <recipe>` (shadcn model), recorded by content hash in `ayas.lock`. No registry
  access at build or runtime.
- Vocabulary: contract (API), primitive (headless implementation), recipe (styled copy).
  No "Ayas Design System", no theme in v1.

## D-16: Project layout (the app directory)

- Fixed root: `ayas.toml`, `ayas.lock`, `app/`, `components/`, `lib/`, `theme.css`,
  `public/`, `tests/`, `AGENTS.md`, `.ayas/`.
- Only `app/` carries routing meaning (`page.rs`, `layout.rs`, `route.rs`, `loading.rs`,
  `error.rs`, `not_found.rs`, `middleware.rs`). Folders starting with `_` are private to
  the scanner (`_components`, `_lib`).
- `components/ui/` receives copied recipes. `lib/` has no router meaning.
- `.ayas/` is generated (target, dev lock, agent token, audit log, bundled docs) and
  never committed.
- `ayas.toml` is the single config file; `app_dir` defaults to `app`.

## D-17: Agent integration (native and secure)

- Surface: `ayas agent init` (managed block in `AGENTS.md`, `.mcp.json`, docs extract),
  `ayas mcp` (stdio bridge, crate `ayas-mcp`, layer L2), `ayas dev` MCP endpoint at
  `/__ayas/mcp` (Streamable HTTP, MCP 2026-07-28).
- Default `[agent] mcp = "read-only"` with the runtime tools listed in PRD section 15.3.
  Write tools require `mcp = "full"` or `ayas dev --agent-write`.
- Security: 127.0.0.1 bind, per-run bearer token in `.ayas/agent/token` (0600), Host and
  Origin checks, no CORS, body limit, rate limit, project-root path jail, secrets denied,
  every call in `.ayas/agent/audit.jsonl`.
- Docs: version-matched Markdown extracted to `.ayas/docs/`; stable diagnostic codes
  `AYAS-<AREA>-<NNN>` with labelled fixes; `--report json` and `--diagnostics sarif`.
- Explicitly out of v1: remote MCP transport, shell execution, arbitrary URL fetch.

## D-18: M0 defaults (review section 6 items closed)

- Events use the HTML names (`onclick`, `oninput`, `onkeydown`, ...), not `on:click`.
- Inline `style="..."` is allowed in v1 as an escape hatch; values are validated against
  the same property grammar as the utility classes.
- `ayas-reactive` stays a separate crate (L0), as in review section 4.1.
- i18n is out of v1; it enters `ayas-router` later.
- Telemetry is off by default and opt-in.
- `.rsx` sugar is already covered by D-02.
- Still an owner action: a crates.io token, then `tools/reserve-crates.sh`.

## D-19: Reactive fibers, shared state and executors (M3.6)

- `ayas-fiber` owns an explicit `Runtime` (no thread-local graph in the new API);
  `Runtime::new()` instances are isolated and `thread_runtime()` is the single
  documented thread default used by islands and the compatibility shim.
- A `Fiber` is the owner scope: signals, memos, effects and child fibers created in
  `fiber.with(..)` belong to it; `dispose()` recursively drops nodes, subscriptions
  and effects. `ayas-reactive` keeps its `Copy` handles and public API as a thin shim
  over the fiber thread runtime.
- Local state lives in the runtime graph. Global state uses `SharedSignal<T>` (`Send +
  Sync`, `RwLock` + version counter) bound into a runtime as `BoundSignal<T>`; writes
  from any thread wake the owner runtime through a coalesced waker inbox and run
  effects on the owner thread only.
- Executors: `ImmediateExecutor` is the synchronous default, `QueueExecutor` defers
  and coalesces effect flushes, and `ThreadPool` runs `Send` compute jobs (workers
  never touch DOM or runtime `!Send` state). `ayas-render-dom::executor::WebExecutor`
  schedules owner-thread work as wasm microtasks (`spawn_local`), keeping DOM commits
  on the document thread; wasm threads (SharedArrayBuffer + cross-origin isolation)
  remain an optional future executor.
- DOM bindings are fine-grained on fibers: attribute and text effects compare with the
  current DOM value and skip equal writes; dynamic text reuses the text node; rebuilt
  elements patch in place, keyed children use `data-ay-key` (builder `.key(..)`) and
  reuse/move existing nodes, only new keys create nodes and missing keys are removed;
  removed subtrees dispose fibers and listeners; listeners run handlers inside one
  runtime batch.
- Compatibility: `#[island]` wasm hydration builds the island inside a fiber through
  `ayas::dom::hydrate_island`; `hydrate_root` remains for tests.

## D-20: Pre-M4 contracts (M3.7)

- **Events**: `ayas_core::Event` carries `EventPayload` (`Input`, `Key` with `Modifiers`,
  `Pointer`, `Focus`, `Composition`, `None`); `Dom::add_listener` handlers take
  `&Event`; the wasm backend fills payloads from web-sys events and the binder runs
  handlers inside one runtime batch. Native renderers reuse the same payload contract.
- **Native style lowering**: `ayas_style::StyleEngine::compile_native` lowers utility
  classes and `@theme` tokens into `native::Style` (colors incl. oklch -> sRGB, px/rem/%
  lengths, spacing, radius, typography, flex basics). Classes outside the subset are
  reported as `unsupported` with reasons; this is the FR-C6 contract for `ayas-scene`.
- **Persisted island state**: `ayas::persisted_signal(key, default)` (sessionStorage on
  wasm, native stub in SSR builds) restores island state across HMR reloads within a
  tab; opt-in, JSON serialized, keys prefixed `ayas:state:<pathname>:<key>`; never for
  secrets.
- **Async PPR**: `Router::page_ppr_async` takes a handler returning `PprPage` (shell
  `Node` with Suspense fallbacks plus `AsyncHole` futures returning HTML `String`,
  `Send + 'static`, 10 s default timeout). The server streams the shell first, resolves
  holes concurrently and emits swap chunks as each resolves; errors and timeouts become
  escaped `data-ayas-hole-error` fragments; hole count mismatch or handler error is a
  normal 500 before streaming. The sync `page_ppr` contract is unchanged.
- **Dev reload**: after a view/server rebuild the dev loop waits (bounded) until the
  restarted app answers on the dev address before broadcasting the HMR reload; watcher
  startup events are drained/snapshotted so one edit triggers one rebuild.
- **VM native environment**: the VM user has no sudo, so M4 native builds/tests run in
  the Docker image `ayas-m4-env` (Debian 13 arm64, Rust 1.99.0, Xvfb, Mesa lavapipe,
  X11/Wayland/xkbcommon/fontconfig/dbus/at-spi). Host Docker attached commands are
  killed after ~0.5 s when blocking, so `tools/m4-vm/m4-docker.sh` runs detached with
  marker polling. Verified: wgpu device+queue on llvmpipe (Mesa 25.0.7), Xvfb 1280x800.
  The adapter is CPU-only; no hardware GPU.

## D-21: Native stack (M4)

- Layers: `ayas-platform` (L0, zero deps: capabilities, safe area, theme, clipboard,
  notify, open_url, raw handle escape hatch, `MockPlatform`), `ayas-scene` (L1:
  geometry, display list ops Rect/Shadow/TextRun/Image/Clip/Layer, deterministic
  FNV-1a hash, damage diff with rect merge and full fallback, Node -> scene tree with
  `ayas_style::compile_native`, taffy 0.17 flex/grid/block layout, parley 0.14 shaping
  with DejaVu registered from bytes and an approximate fallback, font catalog with
  font bytes, accessibility tree with roles/names/values/bounds, hit testing, focus
  order), `ayas-gpu` (L1: wgpu 31 headless `GpuContext` and `SurfaceContext`, sRGB
  offscreen target + readback, instanced rounded-rect SDF pipeline with border and
  alpha, swash glyph atlas + text pipeline, SDF shadows, offscreen layer cache keyed
  by id + content hash + bounds with depth limit 8, `TextureStore` image blits with
  nearest sampling, format-aware renderer, `RenderStats` and RGBA checksum),
  `ayas-desktop` (L3: winit 0.30 host, `DesktopApp` with `render`/`on_event`/
  `on_focus`/`on_node_event`/`on_scene`, winit events mapped to `EventPayload`,
  hit-tested node dispatch, focus traversal, Enter/Space activation, AccessKit 0.25
  adapter with graceful no-bus fallback, `TextEdit` with selection and IME).
- Host runs on the VM only through Docker (`tools/m4-vm/m4-docker.sh`, image
  `ayas-m4-env`: Xvfb + Mesa lavapipe Vulkan, CPU adapter llvmpipe, no hardware GPU).
  GPU and window tests are feature-gated (`gpu-tests`, `window-tests`, `smoke`) and
  verified by the orchestrator in Docker; the default host gate stays device-free.
- `deny.toml` ignores RUSTSEC-2026-0370/0371/0372 (zbus_names, zvariant,
  zvariant_derive marked unmaintained after merging into zbus 6) pulled by
  accesskit_unix 0.24 (zbus 5); drop when accesskit moves to zbus 6.
- Exemplar `examples/desktop-notes` uses the same `rsx!` and signals, a JSON store
  with atomic saves, and `notes_smoke` proving two presented frames plus a headless
  RGBA checksum in Docker.

## D-22: M4.1 native completion (2026-12-30)

- Closed the gaps between the M4 plan and the delivered code before M5: desktop
  platform services handed to apps (`on_platform`, arboard clipboard, validated
  `open_url` restricted to http/https/mailto with `xdg-open`, best-effort
  `notify-send`, `DesktopHandles` with `Arc<Window>`, theme mode); app shortcuts
  (`ShortcutMap`, exact modifiers, repeat ignored, checked before focus dispatch);
  AccessKit `SetValue` routed to `DesktopApp::on_node_value`.
- Text editing and visuals: Host decoration overlay (`on_layout` plus (`on_layout` plus
  `decorations` appended as `Op::Rect` above the scene) with a host focus ring,
  caret and selection computed with the same shaping engine as text painting;
  copy/cut/paste through the platform clipboard with Ctrl shortcuts; focus requests
  (`take_focus_request`) so apps can move host focus after actions (Ctrl+N focuses
  the title field).
- Scrolling: `EventPayload::Scroll`, winit `MouseWheel` mapping, `overflow-y-auto`
  style, `scroll-top` offset with clipped/shifted painting, hit testing and a11y
  bounds, scroll-ancestor dispatch to `on_node_event`, `scroll_into_view`.
- Menus: `ayas_desktop::menu` model and state machine with mnemonics, Alt+letter,
  arrows, Enter, Escape and click handling; native `absolute`/`relative` with
  `top/left/right/bottom` px/percent insets in taffy for dropdown panels; the notes
  exemplar has File/Edit menus.
- Damage rendering: scene emits `Op::Layer` for scroll containers; `ayas-gpu` has
  `FrameTarget` (renderer format), `render_damage` (LoadOp::Load, per-damage-rect
  scissor, partial clear, all op types), `blit_frame` (format-aware full-screen
  quad) and `RenderStats { damage_rects, full_redraw }`; the desktop host keeps the
  previous display list, uses `diff_in`, scales damage to physical pixels, renders
  damaged or full into the persistent frame and blits/presents every redraw
  (`on_frame_stats`). Unchanged frames skip GPU drawing but still present.
  Evidence: `damage: checksum=6b4338ca9a226b0d equal=true`,
  `blit: checksum=2a01f1d878ac319d equal=true`, damaged layer `cached=1 rendered=0`.
- Scene/style bugs found by reviewing the real Xvfb screenshot and fixed: childless
  `input`/`textarea` value promoted to text; text origin offset by border+padding;
  `border` falls back to currentColor text colour and paints as a four-strip ring
  (transparent interior); text shaping tolerance so single-line labels do not wrap
  at the measured boundary; text `color`/`font_size`/`font_weight` inherited from
  the parent element; flex-direction default is row (CSS default); modifier named
  keys map to empty key text and `TextEdit` inserts only single-character keys
  (Shift+letter works).
- Exemplar: runnable `notes` binary (`cargo run -p desktop-notes`), signal-backed
  search input (`ayas::signal`) filtering the sidebar, responsive sidebar
  (`flex-1 min-h-0`, `flex-row`), status pluralisation, 30-note layout tests at
  900x560 and 640x420, and an Xvfb interaction smoke (`tools/m4-vm/notes-interaction.sh`,
  xdotool + xwd converted by `tools/m4-vm/xwd_to_png.py`, `m4-docker.sh --copy`)
  with the screenshot committed at `artifacts/m4/notes-screenshot.png` and outputs
  recorded in `artifacts/m4/evidence.md`.
- Portability: winit builds with `x11` and `wayland` (host check, deny, tests and
  Xvfb smoke pass); `tools/m4-vm/cross-check.sh` runs `cargo check` for
  `ayas-desktop` and `desktop-notes` on x86_64-pc-windows-gnu and
  aarch64-apple-darwin. Those are compile proofs only; runtime on Windows/macOS
  needs the owner PC or CI.
- Policy: `deny.toml` allows BSL-1.0 (Windows-only `clipboard-win`/`error-code` from
  arboard) and keeps the zbus v5 unmaintained advisory ignores; zbus/zvariant are
  on patched 5.19.2/5.15.2.
- Limits: vertical scrolling only, no scrollbar or inertia, rounded border corners
  approximate (straight strips), no animations timeline, no HDR, Windows/macOS
  compile-only proof, AccessKit active only with an AT-SPI bus.

### D-22 addendum: native Windows verification (2026-12-30)

The PC agent (`hermes-MF-PC`, reached over A2A at `127.0.0.1:9910`) cloned
`main` on Windows 11 and ran the real suite and smokes: fmt and clippy clean,
475 tests passed, `window_smoke` and `notes_smoke` presented frames on the
Intel Arc B390 Vulkan adapter with UIA a11y trees (2 and 26 nodes) and readable
Segoe UI text in a 900x560 notes window. This replaced the compile-only Windows
claim and surfaced seven Windows-only defects now fixed on `main`: unused
`Read` import (`ayas-mcp`), unguarded unix symlink test (`ayas-dev`),
`process_alive` always true outside Linux (`ayas-dev` owner lock), clean-test
path separator, stubbed non-unix token entropy (`ayas-mcp` now uses
`getrandom`), unix-only `mode 600` status assertion, and Linux-only font file
paths in `ayas-scene` (now OS-specific discovery: DejaVu, Segoe UI/Arial,
Arial; layout rect snapshot gated to Linux because font metrics differ by OS).
macOS remains compile-check only. A later full `cargo xtask ci` run on the same
PC reached 12/12 PASS at `e5132d6` (`artifacts/m4/windows-gate.json`), after
Windows tooling fixes: verbatim-prefix-free scaffold paths, CRLF-tolerant schema
check, platform exe suffix, overlay/MCP path separator and JSON escaping
matching, taskkill process-tree stop, report error-line preservation, and
stopping the dev server before cache build smoke.

## D-23: Multi-OS CI gate matrix and native checks (2026-12-31)

- Owner rule: the CI checks cover every desktop OS. `.github/workflows/ci.yml`
  runs two jobs over the same four-runner matrix (`ubuntu-latest` linux-x64,
  `windows-latest` windows-x64, `macos-latest` macos-arm64, `macos-15-intel`
  macos-x64), both `fail-fast: false`:
  - `gate`: the full 12-gate `cargo xtask ci --report
    artifacts/m4/ci-<name>.json`, with cargo-nextest 0.9.154, cargo-deny 0.20.2,
    cargo-insta 1.49.0 and wasm-bindgen 0.2.131 installed from pinned release
    assets per OS; the report is uploaded with `if: always()`.
  - `native`: `cargo test -p ayas-gpu --features gpu-tests -- --nocapture` and
    the `window_smoke` / `notes_smoke` binaries built and run with a 90 s bash
    watchdog; Linux installs Xvfb, Mesa Vulkan (llvmpipe), fonts-dejavu-core and
    the X11/xkbcommon runtime libraries and runs the smokes under `xvfb-run -a`.
- Verified on run 52900531296 at `80150c4`: 8/8 jobs green. All four runners
  pass 12/12 gates; the native job passes all 23 GPU tests and both smokes
  (`frames_rendered=2 status=presented`, a11y trees 2 and 26 nodes). Adapters:
  `Apple Paravirtual device` Metal (IntegratedGpu arm64, DiscreteGpu x64),
  `Microsoft Basic Render Driver` Dx12 Cpu (WARP), `llvmpipe` Vulkan Cpu on
  Linux. Hosted macOS runners do have a WindowServer session. Standard
  hosted runners are free on the public repo.
- Portability fixes the matrix forced, committed before the green run:
  `94d6bb6` (CI matrix, unix `process_alive` via `libc::kill(pid, 0)`, portable
  `sleep`/`true` test helpers), `a80b225` (per-call unique test temp paths via a
  process atomic counter; macOS clock granularity made pid+nanos collide in
  parallel tests, plus cache prune tie-break by path), `46aa751` (MCP drains the
  request body before early 401/403 responses; unread body with
  `Connection: close` sends TCP RST and the client got `ConnectionReset` on
  macOS), `a166489` (`doc = false` on the `ayas-cli` `[[bin]]`; its rustdoc
  output collided with the `ayas` lib), `80150c4` (native job and portable font
  discovery in the GPU effects test).
- Windows 11 on the owner PC (D-22 addendum) remains the hardware-GPU and UIA
  proof; CI adds hosted Linux/Windows/macOS runtime proof on every push.
  `tools/m4-vm/cross-check.sh` stays compile-only.

## D-24: Shared native host core (`ayas-native`, 2026-12-31)

- M5 needs the focus, text edit, shortcut, menu, overlay, accessibility and
  damage-render logic already tested on desktop for Android and iOS. Instead of
  forking it per adapter, the winit-free modules move into a new L2 crate,
  `ayas-native`, together with the `NativeApp` trait.
- `ayas-native` depends only on L0/L1 crates (`ayas-core`, `ayas-scene`,
  `ayas-gpu`) plus `accesskit 0.25`; no winit, arboard, tokio or L2+ crate.
  `xtask/src/deps.rs` maps it to L2. The name returned 404 on crates.io and joins
  `tools/reserve-crates.sh`; PRD section 5.1, review section 4.1 and the charter
  list it in the same sprint.
- `ayas-desktop` re-exports the moved modules and `NativeApp as DesktopApp`, and
  adds `DesktopPlatformApp::on_platform` for its desktop-only service hook. The
  in-repo desktop apps implement `NativeApp` (plus the hook in desktop-notes).
- `host_render` takes a plain `PixelSize` instead of `winit::dpi::PhysicalSize`,
  so Android and iOS hosts call the same damage/render path.
- No behaviour change: moved unit tests keep their assertions, workspace tests
  and clippy stay green, and the native CI job runs the desktop smokes unchanged.

## D-25: Android host, toolchain and runtime limits (2027-01-01)

- Host: `ayas-android` (L3) uses `android-activity 0.6.2` with the
  `native-activity` feature only (no game-activity, so no C++ glue and no C
  compiler in the build). `AndroidApp::window_insets()` returns `None` on this
  backend; the safe area comes from JNI
  `getWindow().getDecorView().getRootWindowInsets()` with
  `getInsets(WindowInsets.Type.systemBars())` combined with `content_rect()` and the
  density scale. Entry is `android_main(app)` with `set_android_app` and
  `run_with_options` over `ayas_native::NativeApp` plus
  `AndroidPlatformApp::on_platform`.
- Rendering: wgpu 31 Vulkan surface from the `ndk::native_window::NativeWindow`
  (raw-window-handle 0.6 wrapper with `AndroidDisplayHandle`); redroid15 exposes
  software Vulkan (`SwiftShader Device (LLVM 16.0.0), Vulkan Cpu`). Density is
  `dpi / 160.0` from `app.config().density()`; layout stays logical
  (`size / scale`) and `DisplayList::scaled(scale)` renders physical pixels while
  `diff_in` stays logical (also fixes hi-DPI desktop). Text discovery gained an
  Android arm (`/system/fonts` Roboto and Droid Sans; redroid registers 3 fonts).
- Input and text: `MotionEvent`s map to pointer events with same-node
  pointerup-to-click synthesis; `hit_test` skips only tag-less text nodes because
  `input`/`textarea` carry their displayed value as node text (desktop-notes search
  benefits too). Focus uses the shared `FocusManager` and a11y tree. Soft keyboard
  syncs through `show_soft_input`/`hide_soft_input`/`set_ime_editor_info` when
  `NativeApp::wants_soft_input` changes; IME `TextEvent`s become `ime`/`composition`
  events, `TextAction`s become `imeaction`, hardware keys map to desktop key names,
  and `TextEdit` drives caret and selection decorations.
- Platform services use `jni 0.21` (stable `JNIEnv` API) for clipboard, Toast,
  ACTION_VIEW `open_url`, Vibrator and `checkSelfPermission`/`requestPermissions`;
  Toast and `startActivity` run on the Java main thread through
  `run_on_java_main_thread`. Accessibility uses `accesskit_android 0.10.0` with
  `embedded-dex` (its own jni 0.22 `Env`; the two jni versions coexist) on the
  Activity content view (`android.R.id.content`), publishing `build_tree_update`
  (15 nodes) and routing a11y actions into the host loop.
- Toolchain: no Gradle. `tools/android/build-apk.sh` runs `aapt2 link`, zip,
  `zipalign` and signs with `apksigner`; on arm64 hosts it bridges aapt2/zipalign
  through the x86_64 `android-build` container (host path `/srv/hermes-vm/data`
  mounted at `/opt/data`) while `apksigner` runs on the host arm64 JRE (Temurin 21)
  because QEMU signing took ~16 minutes for a 47 MB APK. `adb.sh` drives redroid15
  at `172.17.0.4:5555` through the same container and retries after uninstalling on
  signature mismatch; `redroid-smoke.sh` automates the demo with uiautomator-resolved
  taps and python3 JSON assertions.
- CI: hosted `ubuntu-latest` preinstalls SDK 34, NDK r27c and a JDK; the `android`
  job runs Android-target clippy for `android-demo`, builds the cdylib, packages the
  demo APK through the direct x86_64 path, verifies the signature and uploads
  `android-demo-apk`. The VM has no KVM, so emulator runtime stays out of CI;
  runtime proof is redroid15 on the VM (sprints 75-78) with screenshots and logs in
  `artifacts/m5/`. Limits: software Vulkan only and no hardware Android device run;
  `open_url` requires an installed VIEW handler (WebView shell on redroid); the
  smoke `services` counter resets on relaunch (`android-demo` restores
  `state.json`); predictive-back gesture is not opted in (legacy BACK key path);
  only the first touch pointer is used.

## D-26: iOS host, demo, simulator CI and mobile limits (2027-01-01)

- Host: `ayas-ios` (L3) depends on `ayas-native` and `ayas-gpu`, with iOS-only
  modules under `src/ios/` built on `objc2 0.5.3` (`declare_class!`, feature `all`
  on objc2-foundation/ui-kit/quartz-core). Entry is
  `run_main(argc, argv, app)` / `run_main_with_options`, storing the app in a
  thread-local and calling `UIApplicationMain(argc, argv, None, Some("AyasAppDelegate"))`.
  The delegate (`UIApplicationDelegate`, no custom `init`; window/view/display link
  live in the thread-local because a protocol-block `init` fails class
  registration) creates a `UIWindow` with a root `UIViewController` whose view is
  `IosView` (`UIView`, class method `layerClass` returning `CAMetalLayer`) and
  forwards background/foreground/memory-warning/terminate. `CADisplayLink` ticks
  call `render_if_dirty`: the scene pipeline is shared with Android (`render_surface`,
  logical points with `PixelSize = bounds * contentScaleFactor`), dirty-only redraw
  plus one settle frame after the first draw; logs go to flushed stdout
  (`ios_lifecycle:`, `ios_frame:`, `ios_focus:`, `ios_platform: safe_area`,
  `ios_a11y:`). Touches map to pointer events with hit testing, focus and click
  synthesis; `pressesBegan`/`pressesEnded` map hardware key events into `TextEdit`.
  `IosPlatform` provides safe area from `safeAreaInsets` (points), theme from
  `traitCollection`, clipboard via `UIPasteboard`, validated `open_url`, and
  returns Unsupported for notifications. Accessibility uses `accesskit_ios 0.3`
  `SubclassingAdapter::for_window` with an action queue.
- GPU: device creation requests `adapter.limits()` because the iOS Simulator
  reports `max_inter_stage_shader_variables = 15` while the default descriptor asks
  for 16. The simulator's `MTLSimDevice` aborts in
  `newIndirectCommandBufferWithDescriptor` during wgpu-hal 31.0.1's indirect
  command buffer probe (its `is_virtual` heuristic only checks the device name for
  "virtual"). Setting `STRICT_WEBGPU_COMPLIANCE` disables the probe but also filters
  out the non-compliant simulator adapter, so `wgpu-hal 31.0.1` is vendored under
  `vendor/wgpu-hal` via `[patch.crates-io]` with `is_virtual` also true for
  `target_abi = "sim"`; remove the patch when wgpu fixes simulator detection
  upstream. `ayas-scene` font candidates gain an iOS arm (SF Pro SFNS.ttf,
  SFNSRounded, New York, Arial; redroid/Android arm unchanged).
- Demo and CI: `examples/ios-demo` is a staticlib+rlib crate with a `rsx!` screen
  (blue `bg-primary` canvas, `pt-16` root padding below the status bar/Dynamic
  Island, heading "Ayas iOS", subtitle, `Taps` counter, `[x] Milk` and `Bread` cards,
  "Tap me" button) and `ayas_ios_demo_main` C ABI. `tools/ios/` has `main.m`,
  `build-sim-app.sh` (cargo build for `aarch64-apple-ios-sim`, native-static-libs
  flags, clang iphonesimulator link, Info.plist without scene manifest, ad-hoc
  codesign) and `run-sim-app.sh` (first available iPhone from `simctl list -j`,
  boot, bootstatus, install, `launch --console-pty`, poll for
  `ios_demo: ready frames=2` up to 90 s, `simctl io screenshot`, terminate,
  shutdown). The hosted `ios` job on `macos-latest` (macOS 26 arm64, Xcode 26.6,
  iOS 26 simulators) keeps the device/sim target clippy and checks, builds the
  bundle, runs the simulator recipe and uploads `ios-demo-evidence`
  (`ios-window.png`, `ios-run.log`) with `if: always()`. Runtime proof: CI run
  53092942914 on `6390adf` (`ios` job success),
  `ios_frame: frame=1 full_redraw=true rects=4 text_glyphs=51`, safe area
  `top=62 right=0 bottom=34 left=0`, `ios_a11y: nodes=14`; screenshot inspected
  visually and copied to `artifacts/m5/ios-window.png` with `ios-run.log`.
- Limits: runtime proof is the iOS Simulator on hosted macOS runners, not a
  hardware iPhone (device build/signing needs Xcode and an Apple team); the
  software keyboard and UITextInput IME are not implemented (hardware key events
  only); notifications return Unsupported; no back gesture; only the first touch
  pointer; no scene manifest (legacy AppDelegate window lifecycle); the vendored
  wgpu-hal patch is a local workaround; iOS builds need a macOS toolchain.

## D-27: Platform and NativeApp contract v2 proposal (2027-01-01, sprint 83)

Status: proposal from the sprint 83 parity audit (`docs/api-parity.md`);
implementation and owner sign-off in sprint 84. No API is frozen before sprint
102.

- `Capabilities` gains narrowly scoped flags: `wheel`, `multi_touch`, `haptics`,
  `permissions`, `theme_change_events`, `lifecycle`. Existing flags stay
  (`pointer`, `touch`, `hover`, `virtual_keyboard`, `ime`, `a11y`,
  `back_gesture`, `notifications`). Flags describe contract-level support at
  runtime; a false flag is allowed only when the OS forbids the feature (for
  example notifications before permission).
- `Platform` gains service methods: `vibrate(ms: u32)`, `has_permission(name)`
  and `request_permission(name)` returning a shared `PermissionState`
  (`Granted`, `Denied`, `NotDetermined`), notification permission/status
  (`notification_permission`, `request_notification_permission`), and a
  notification outcome so toast and system notification are distinguishable
  (`notify` keeps the title/body signature and returns `NotifyOutcome::Toast` or
  `NotifyOutcome::System`; `Unsupported` is returned only for true N/A or when
  the runtime forbids it). Android inherent `vibrate`/permission methods move
  behind the trait; iOS implements the same surface.
- Theme and safe-area changes reach apps through a push hook on the published
  contract (`PlatformChange::{Theme, SafeArea, ImeHeight}` delivered via
  `NativeApp::on_platform_change` or a `Platform` subscription, chosen in sprint
  84 after checking main-thread constraints). Polling `theme()`/`safe_area()`
  stays valid.
- Lifecycle and persistence: `NativeApp` gains `on_pause`, `on_resume`,
  `on_visibility(bool)`, `on_save_state`/`on_restore_state` with opaque
  byte-buffer state plus a `state_format_version`; hosts call them at Android
  pause/stop, iOS background/foreground/terminate, desktop close/reopen (user
  data dir) and web visibility/page lifecycle. `on_data_dir` is called by every
  host that has a writable data directory (desktop and iOS add it; web is N/A).
- Input detail: `EventPayload` gains pointer identity and wheel deltas for
  multi-pointer and two-axis wheel parity (`Pointer` carries `id: u32`;
  `EventPayload::Wheel { delta_x, delta_y, phase }` or an equivalent typed
  extension) and every host consumes `take_focus_request` and
  `text_input_state`. Text composition stays behind `text_input_state` and
  `ime`/`composition` events.
- Web: a wasm `WebPlatform` in `ayas-render-dom` implements the same `Platform`
  trait for clipboard, `open_url`, theme (matchMedia), safe area (viewport
  metrics or CSS env probing), notifications (Notification API with permission
  state), vibration, permissions (`navigator.permissions`), visibility and
  `raw_handle` N/A; exposed as `ayas::dom::platform()`. Rows that the browser
  cannot support (for example system back gesture, haptics without a vibration
  motor) are `N/A` or `Limit` in `docs/api-parity.md`.
- Menus remain the shared `ayas-native::menu` model; only desktop exposes a
  platform menu bar, Android/iOS are `N/A` (no menu bar concept) and web menus
  are app UI.
- Error semantics: `PlatformError::Unsupported` is reserved for `N/A` platforms
  and runtime-forbidden operations; permission denial is `PermissionState`, not
  an error; an OS failure is `PlatformError::Other`.
- Scope remains limited to the rows in `docs/api-parity.md`; the v2 contract does
  not add networking, telemetry, file pickers or share sheets (out of 1.0).
