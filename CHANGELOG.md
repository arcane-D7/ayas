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
  (`.github/workflows/ci.yml`): a `gate` job runs the 12 gates and a `native` job
  the GPU pixel tests and desktop window smokes on `ubuntu-latest`,
  `windows-latest`, `macos-latest` and `macos-15-intel`, with pinned gate tools.
- `ayas-elements`: generated HTML and ARIA schema (`114` elements, `127` roles) with
  lookups, ARIA validation and nearest-name suggestions; `cargo xtask gen-schema`
  and the `SCHEMA` gate.
- `ayas-reactive`: `Copy` signals, lazy memos, effects, owner scopes, `batch` and
  `untrack`.
- `ayas-core`: `Node` IR (elements, text, fragments, static subtrees, dynamic slots,
  attributes, listeners, keys); `a11y` tree builder with insta snapshots and the
  `SNAP` gate; `IntoNode`, `IntoAttr`, `IntoOptionalAttrText` conversions.
- `ayas-macros`: `rsx!` parser and codegen (elements, attributes, classes, events,
  spreads, keys, fragments, dynamic slots) with schema/ARIA validation and trybuild
  diagnostics; `rsx_file!` for `.rsx` files.
- `ayas-render-ssr`: `render`, `render_document`, `write_node`, text and attribute
  escaping; insta HTML snapshots; `WASM` gate.
- `ayas-router`: `app/` scanner (`page.rs`, `route.rs`, layouts, boundaries,
  middleware, route groups, private folders), matcher with static > dynamic >
  catch-all precedence, route-conflict errors and typed URL/param helpers.
- `ayas-style`: `@theme` token parser, literal class scanner, utility compiler v0
  (spacing, sizing, colors, typography, radius, shadow, grid, variants, arbitrary
  values), unknown-class reporting and golden CSS snapshots.
- `ayas-server`: axum-based HTTP facade (`Router`, `Server`, `RequestContext`,
  `Body`, `ServerError`, `http` re-exports), SSR page dispatch with `ayas-router`
  patterns, API routes, 404/405 handling, tower `Service` and `serve`.
- `ayas-router`: `RoutePattern` (parsed pattern matching and rank keys); static
  segments may contain dots (for example `/style.css`).
- `ayas-elements`: `meta` accepts `charset`.
- `ayas`: facade crate re-exporting the core IR, `rsx!`, reactivity, SSR renderer and
  server (`ayas::prelude`), with `extern crate self as ayas` for macro hygiene.
- `ayas-cli`: `ayas new`, `ayas dev` (CSS compile, build, run, restart on changes,
  Ctrl-C stops the app) and `ayas build`, plus the `ayas` binary.
- `xtask`: `CLI` gate running the end-to-end `ayas new hello` + `ayas dev` smoke test.
- `ayas-build` (M1): `generate_routes` / `write_routes` scan `app/` and generate
  `.ayas/gen/routes.rs` (modules, nested layouts, not-found page); `route.rs` rejected
  until M2. `ayas new`, `ayas dev` and `ayas build` regenerate the file; the hello
  template uses `generated::register`
- `ayas-assets` (M1): SHA-256 manifest of `public/` with hashed `/assets/<name>.<hash>.<ext>`
  URLs, `manifest.json` and `copy_public` into `.ayas/public`.
- `ayas-server`: `Router::static_dir(prefix, dir)` (sanitized static files, MIME types,
  immutable cache for `/assets/`), `Body::from_bytes`; CSS moves to `.ayas/public/style.css`
  and the hello template serves everything through `static_dir`.
- Islands (M1): `ayas_core::{Props, island::wrap}` (flat JSON props, `<ayas-island>`
  wrapper), SSR emits `<ayas-slot data-ay="N">` markers inside islands, `#[island]`
  attribute macro (SSR wrapper + wasm32 `__ayas_hydrate_<name>` entry), facade re-exports
  `island`, `Props` and the `Into*` conversion traits.
- `ayas-render-dom` (M1): `Dom` trait + hydration engine (slot effects, dynamic
  attributes, listeners, mismatch fallback), wasm32 `web-sys` backend, facade features
  `ssr` (default) and `dom`.
- `ayas-build`: island scanner (`scan_islands`), `.ayas/gen/islands` cdylib generation,
  wasm32 build, `wasm-bindgen --target web` outputs (`islands.js`, `islands_bg.wasm`,
  `islands-init.js`); `#[island]` keeps function visibility.
- `xtask`: `ISLANDS` gate (fixture island to wasm + wasm-bindgen); CI/CONTRIBUTING
  install wasm-bindgen 0.2.131.
- Server functions (M1): `#[server]` macro (JSON `POST /__ayas/fn/<name>` handler, host
  wrapper, wasm32 fetch client stub), `RequestContext::{body_bytes, body_str, memoize}`,
  body collection with a 1 MB default limit, `ayas_render_dom::{fetch_text, spawn,
  ServerError}`, `ayas::spawn`; generated routes register server functions; template and
  islands crates depend on serde/serde_json.
- Static export (M1): `pub const STATIC: bool = true;` marks a page, generated
  `static_routes()`, `ayas_server::export_static` (writes `.ayas/static/**/index.html`),
  `ayas build` runs `<binary> --ssg=.ayas/static`; dynamic static pages are a build error.
- CLI templates (M1): `ayas new <name> --template blog` creates a 3-page blog
  (`/` and `/about` static, `/posts/[slug]` with `#[island] post_island` and
  `#[server] load_post`/`ping`); the CLI gate builds the blog, checks the static
  export and island bundle, serves it and POSTs the server functions.
- API routes (M2): `app/**/route.rs` exports uppercase HTTP method functions (`GET`,
  `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`, `OPTIONS`) registered by the generator;
  `EmptyApiRoute` build error; `ayas_server::{Json, Query, Path}` extractors and
  `json_response`/`json_with_status` helpers (serde, serde_json, serde_urlencoded).
- Controllers (M2): `#[controller("/prefix")]` on inherent impls with `#[get/post/put/patch/delete/head/options("...")]` methods generates `__ayas_controller_register`; the
  build scans `app/**` for controller files and chains them in `generated::register`;
  trybuild diagnostics cover prefix, self receiver and async methods.
- Middleware (M2): `Router::middleware(prefix, handler)` with `Next::run(ctx)` in onion order
  (shortest prefix first, stable ties), `app/**/middleware.rs` discovery with route-group
  skipping and `DynamicMiddleware` build error, middleware wraps pages/API/static/404/405.
- Streaming (M2): `ayas_server::{SseEvent, SseSender, Sse, sse_channel}` streaming
  `text/event-stream` bodies; `Router::ws(pattern, handler)` with `WsSocket`/`WsMessage`/
  `WsError` (axum upgrade hidden, non-upgrade GET -> 400, middleware not applied to WS in M2).
- Cache (M2): `ayas-cache` (bounded in-memory TTL store, tags, `global()`,
  `revalidate_tag`/`revalidate_path`), `#[cache(ttl = N, tags = [".."], key = "..")]`
  macro, `Router::page_cached` + `pub const REVALIDATE: u64 = N;` with
  `x-ayas-cache: HIT|MISS` headers; static pages win over REVALIDATE.
- OpenAPI (M2): `ayas_server::openapi::{RouteDoc, document, response}` (OpenAPI 3.1,
  deterministic), `#[openapi(body = T, query = Q, response = R, summary = "..")]` on
  controller methods with `schemars` schemas, generated `GET /openapi.json` when
  controllers exist; `schemars = "1"` added to templates and facade dev-dependencies.
- Primitives v0 (M2): new `ayas-primitives` crate re-exported as `ayas::primitives`;
  unstyled `dialog::Dialog` and `menu::Menu` (signal state, ARIA/data-state, click listeners,
  `handle_key`), a11y-tree insta snapshots, facade same-layer edge for `ayas-macros`.
- Primitives v0 (M2, cont.): `tabs::Tabs` (roving selection, hidden panels, key handling),
  `tooltip::Tooltip` (hover/focus listeners, Escape) and `disclosure::Disclosure`
  (aria-expanded toggle) with a11y-tree snapshots; a11y tree treats dynamic `hidden`
  resolving to none as absent.
- Todo template (M2): `ayas new todo --template todo` with `#[controller("/api/todos")]`
  CRUD, `ayas-cache` list caching (`x-ayas-cache: HIT|MISS`) and tag revalidation, SSE
  `/api/todos/events` (`event: todo`), generated `/openapi.json`, a static shell page and
  `todo_board` wasm island using the new `ayas::dom::fetch` helper; CLI gate covers CRUD,
  cache headers, SSE and OpenAPI.
- PPR core (M3): `NodeData::Suspense` + `Node::suspense(fallback, content)`, rsx!
  `<Suspense fallback={expr}>` tag, and `ayas-render-ssr::{render_stream,
  render_document_stream, render_shell, render_document_shell, hole_swap_chunk,
  StreamOutput}` (shell placeholders `<ayas-suspense data-ayas-hole="N">`, swap chunks
  with `<template data-ayas-ppr>` + inline script).
- PPR routes (M3): `pub const PPR: bool = true;` pages generate `.page_ppr` +
  `ppr_routes()`; `Router::page_ppr` streams the shell + `<template data-ayas-ppr>` swap
  chunks (`x-ayas-ppr: stream`), HEAD returns the shell headers; `export_site` writes
  static pages and PPR shells to `.ayas/static`; blog template adds `/preview` with an
  island inside the Suspense hole.
- Dev orchestrator (M3): new `ayas-dev` crate (config, paths, CSS, assets, routes,
  build and dev loop moved from `ayas-cli`); `notify` watcher with debounce + polling
  fallback; `.ayas/dev/lock` JSON; slim dev profile (`CARGO_PROFILE_DEV_DEBUG=0`);
  `deny.toml` allows CC0-1.0 for `notify 8.2.2`.
- HMR (M3): `ayas-dev::hmr` loopback WebSocket server + browser client (`/__ayas/hmr.js`),
  `AYAS_DEV_HMR_URL` HTML injection in `ayas-server`, CSS-only change fast path
  (regenerate `style.css` + broadcast `css`, measured 86 ms round trip in the CLI gate),
  reload broadcast after rebuilds, `hmr_port` in `.ayas/dev/lock`.
- Error overlay (M3): `ayas-dev` parses `cargo --message-format=json` diagnostics into
  structured records (`Diagnostic`, ANSI stripping), serves an HTML overlay on the dev
  address when builds fail, exposes HMR `/__ayas/status`, keeps watching and recovers on
  fix; CLI gate break/fix measured (`overlay shown in 302 ms; app restored in 909 ms`).
- Doctor and clean (M3): `ayas doctor [--json] [--why CRATE]` (disk categories, top
  crates, cache stats, budget/warn thresholds from `[budget]` in `ayas.toml`), `ayas clean
  [--all] [--older-than SPEC] [--cache]`, `ayas build --report json|PATH`; CLI gate
  checks doctor output.
- CAS cache (M3): `ayas-build::cache` (sha256 content-addressed blobs in `~/.ayas/cache`,
  `AYAS_CACHE_DIR` override, stats, LRU quota prune, clear); CSS output and islands
  bundles cached (`BuildReport.css_cache_hit` / `islands_cache_hit`); CLI gate sees
  `cache: css hit + islands hit` on the second build.
- Agent surface (M3): new `ayas-mcp` crate with per-run token (`.ayas/agent/token`,
  mode 0600), JSONL audit log, read-only JSON-RPC MCP endpoint mounted on the HMR
  listener at `POST /__ayas/mcp` (Host/Origin checks, no CORS, 10 tools), dev provider
  for diagnostics/routes/logs/cache/metadata, `ayas agent init|status|log|off`;
  `.ayas/dev/lock` gains `mcp_port`.
- Stdio MCP and docs (M3): `ayas mcp` (line-delimited JSON-RPC, tools `ayas_index`,
  `ayas_call`, `ayas_docs`, forwards to the dev HTTP MCP endpoint through
  `.ayas/dev/lock` + bearer token); bundled Markdown topics; `ayas docs [topic]` and
  `ayas explain <code>`; CLI gate runs stdio forwarding and `ayas agent init`.
- M3 close (2026-12-28): README + PLAN-M3 complete with measured evidence (fresh
  hello build 66 s, target 285 MB, doctor total 294 MB, CSS HMR 85 ms, overlay 301 ms,
  restore 910 ms, cache hits, MCP routes + `get_errors`).
- M3.5 hardening (2026-12-28, sprints 39-44): dev run ownership lock and run-scoped
  cleanup, fail-closed token entropy, MCP Host/Origin/body-limit/rotation hardening,
  clean failure reporting + scope + symlink safety, CAS quota pruning on stores, global
  HEAD body suppression, query-aware page cache with variant revalidation, PPR eager-hole
  contract docs/tests, strict ayas.toml validation, transactional agent init, design
  tokens on the configured CSS path, live dev request insights (`/__ayas/insights` +
  MCP tool), deterministic MCP client test stub.
- M3.6 reactive fibers (2026-12-28, sprints 45-50): `ayas-fiber` explicit runtime and
  fiber tree, `SharedSignal`/`BoundSignal` multi-thread state with owner-thread waker
  sync, executors (`Immediate`, `Queue`, `ThreadPool`, `WebExecutor` wasm microtask),
  `ayas-reactive` shim on fibers, fiber-owned island hydration, guarded attr/text
  bindings, nested bindings, listener cleanup, keyed `data-ay-key` reconciliation with
  DOM move primitives, per-event runtime batching, counting-DOM proof tests, ADR D-19.
- M3.7 pre-M4 contracts (2026-12-28, sprints 51-55): typed event payloads across core,
  WebDom and binder; native Style lowering in ayas-style; persisted island signals via
  sessionStorage; async PPR holes (`page_ppr_async`, `PprPage`, `AsyncHole`, concurrent
  swap chunks with timeout/error fragments); SSR-safe `ayas::persisted_signal` facade;
  dev reload readiness wait and watcher startup dedupe; `tools/m4-vm/` Docker recipe and
  verified VM environment; ADR D-20.
- M4 native (2026-12-29, sprints 56-64): ayas-platform, ayas-scene (taffy layout,
  parley text, display list/diff, a11y tree, hit testing, focus order), ayas-gpu
  (wgpu 31 headless/surface, rounded rects, glyph atlas, shadows, layers, images),
  ayas-desktop (winit 0.30 host, event mapping, focus, AccessKit, TextEdit),
  examples/desktop-notes with rsx! and notes_smoke, Docker verification recipe.
- M4.1 native completion (2026-12-30, sprints 65-72): desktop platform services and
  shortcuts, AccessKit SetValue, decoration overlay with focus ring/caret/selection,
  clipboard editing, wheel scrolling with clipped containers, menu bar with absolute
  dropdowns, damage-driven redraw with persistent frame and scene layers, visual
  scene/style fixes from screenshot review, runnable notes exemplar with signal
  search and Xvfb xdotool interaction + PNG screenshot evidence, Wayland feature and
  Windows/macOS cargo check script.
- M5 Android half (2026-12-31 to 2027-01-01, sprints 73-79): `ayas-native` L2 shared
  native host core (focus, TextEdit, shortcuts, menus, overlay, AccessKit mapping,
  damage/render helpers with `PixelSize`, `NativeApp` with back, soft input, data
  dir and IME state hooks); `ayas-android` L3 NativeActivity + wgpu host
  (lifecycle, density scaling via `DisplayList::scaled`, touch hit testing with
  click synthesis, focus, damage redraw with `RenderStats`, soft keyboard / IME /
  hardware keys with caret and selection decorations, JNI platform services: safe
  area, clipboard, Toast, validated `open_url`, haptics, permission helpers;
  AccessKit tree via `accesskit_android` `embedded-dex`; back handling); shared
  fixes (`DisplayList::scaled`, `hit_test` text-only skip so fields are tappable);
  `tools/android` (NDK linker wrapper, Gradle-free `build-apk.sh` with container
  bridge and host JRE signing, `adb.sh`, `redroid-smoke.sh`); `examples/android-demo`
  rsx! list app with JSON state; hosted `android` CI job building and uploading the
  demo APK; ADR D-24 and D-25.
- M5 iOS half (2027-01-01, sprints 80-82): `ayas-ios` L3 host over `ayas-native`
  (objc2 0.5.3 AppDelegate/IosView with CAMetalLayer, `run_main(argc, argv, app)`,
  CADisplayLink dirty rendering with settle frame, touch/focus/click dispatch,
  hardware key events into TextEdit, IosPlatform safe area/theme/clipboard/open_url,
  accesskit_ios 0.3 SubclassingAdapter); `ayas-scene` iOS system font candidates;
  GPU device requests adapter limits and vendored `wgpu-hal` patch skips the
  simulator ICB probe; `examples/ios-demo` rsx app staticlib with `ayas_ios_demo_main`;
  `tools/ios` main.m, simulator build/packaging and `simctl` run helpers; hosted
  `ios` CI job on `macos-latest` boots an iPhone simulator, launches the app and
  uploads `ios-demo-evidence`; artifacts `ios-window.png` and `ios-run.log`; ADR
  D-26.
