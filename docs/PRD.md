# Ayas: Product Requirements Document (PRD)

| | |
|---|---|
| **Status** | Draft v0.1, pending owner review |
| **Date** | 2026-12-27 |
| **Owner** | Marcos Freitas (ArcaneD7) |
| **Target repository** | `arcane-D7/ayas` (to be created) |
| **License** | MIT OR Apache-2.0 (crates), decision open |
| **Name** | Ayas, Sanskrit *ayas* (अयस्), "iron/metal" (ties to Rust/ferrum) |

---

## 0. Executive summary

Ayas is a **full-stack, multi-target framework written in Rust**:

- **One language, one project, every target**: web (SSR/streaming/SSG/hydrated WASM), desktop and mobile (native GPU rendering, no WebView), APIs and jobs.
- **Incremental UI rendering**: fine-grained signals, DOM patching in the browser (no VDOM), and on native a scene graph → display list → `wgpu`/`vello` with dirty-rects, layers and glyph atlas.
- **Tailwind v4 compatible utility-first styling**: reads and compiles Tailwind CSS (Rust engine: class scanner + `lightningcss`), with native design tokens (e.g. Kelor's Orvalho).
- **Integrated backend**: file-based API routes, typed "server functions", modular controllers, extractors, middleware, SSE/WebSocket, cache with tags, jobs.
- **Incremental, slim build system**: persistent content-addressed cache, enforced disk budget, GC, dev profiles without debuginfo, and a `ayas doctor` mode that measures the disk cost of everything.
- **Next.js-level DX**: `ayas dev` (watcher + HMR + error overlay), `ayas build`, `ayas start`, `ayas new` scaffolding, route type generation.

Working slogan: **"Next.js ergonomics. Rust performance. Native where it matters."**

MVP success KPIs:
1. `ayas new` → `ayas dev` → page with 1 interactive island + 1 API route + Tailwind styles in **< 60 s** (cold build) and **< 1 s** incremental reload.
2. Target dir of an example project **< 1.5 GB** (vs. typical 3-10 GB), with `ayas doctor` showing the mapping.
3. Production binary: **< 20 MB** (without assets); page WASM: **< 100 KB gzip** for a simple island.
4. TTFP (time to first byte) of the static shell **< 50 ms** local; SSR streaming with a dynamic hole filled in **< 200 ms**.
5. Zero `unsafe` in framework code outside platform adapters (auditable per crate).

---

## 1. Context and problem

### 1.1 State of the art (research, Dec 2026)

**Full-stack Rust frameworks (web):**
- **Leptos 0.8.23 (0.9 RC)**: fine-grained signals (no VDOM), `view!` macro, SSR + hydration + streaming + **islands** (only what is `#[island]` goes to WASM), `#[server]` functions via `server_fn` with pluggable codecs, Axum/Actix integrations, `cargo-leptos` tooling. It is the "Next.js of Rust" for pure web (17-21k ★).
- **Dioxus 0.7.10 (0.8 alpha)**: React-like model (`rsx!`, hooks/VDOM + signals), **multi-target** (web WASM, desktop/mobile via WebView, SSR, LiveView, TUI), `dx` CLI with **subsecond hot-patching** (experimental; <1 s), fullstack on Axum with server functions, SSE, WebSocket, uploads (~39k ★). Mobile is WebView; native WGPU rendering experimental.
- **Yew 0.2x**: `html!`, Elm-like, largest component ecosystem, Trunk, no serious SSR.
- **Sycamore / Perseus / Maud / Askama / MiniJinja**: niche pockets.
- **Astro** (islands) and **SvelteKit/Next.js** (JS) are the DX reference.

**Next.js 16 (Oct 2025; docs 2026):** Cache Components (PPR by default in the App Router; `use cache`, `revalidateTag`), stable Turbopack with persistent **file-system caching**, typed routes, Server Functions/Actions, streaming SSR, metadata API, route groups. A "Next.js-like" Rust framework must offer this minimum today.

**Styling:** **Tailwind CSS v4** is a Rust rewrite: the **Oxide** scanner (parallel) + **LightningCSS** (parse/@import/prefix/minify in a single pass), `@theme` in CSS, OKLCH. crates.io already has bridges: `tailwind` 0.7 (Tailwind 4 compiler in Rust), `lightningcss`, `tailwind-embed` 0.2, `tailwind-typed` (build-time class checking).

**Build/storage (the problem):**
- `target/` size is the **2nd most common complaint** in Rust (State of Rust 2025 survey; 1st = compile speed).
- Rust/Cargo has an official goal to reduce the target dir (2026 goal). Nightly experiment (Aug 2026): `-Zembed-metadata=no` avoids duplicating metadata between `.rmeta` and `.rlib`. On Cargo itself: dev+incremental+debuginfo 3151 → 2911 MiB (-7.6 %), dev without incremental without debuginfo 1000 → 759 MiB (-24 %), release with debuginfo 807 → 537 MiB (-33 %).
- **Own measurement (VM, rustc 1.95.0, arm64):** Axum+tokio+serde+serde_json+tower-http mini-app:

| Dev profile | Cold build | `target/` |
|---|---|---|
| default (debug=2, incremental) | 47 s | **271 MB** |
| debug=line-tables-only | 42 s | 219 MB (-19 %) |
| **debug=0 (slim)** | 40 s | **153 MB (-44 %)** |
| incremental rebuild (touch main.rs) | n/a | **0.7 s** |

- Real project (Kelor daemon, Rust workspace on the VM): `target/` = **1.4 GB**: deps 767 MB, `incremental/` 416 MB, `build/` 157 MB, binary 26 MB.
- Existing tools: `sccache` (shared cache), `cargo-hakari` (feature unification), `cargo-sweep` (cleanup), `mold`/`lld`/`rust-lld` (linking), `cargo-nextest`, `bacon`, `cargo-watch`, the **Cranelift** backend (faster dev, still experimental/nightly).

### 1.2 Gaps (the space Ayas occupies)

| # | Gap | Who fails today |
|---|---|---|
| G1 | Coherent full-stack Rust: file-based routing + SSR/SSG/cache + API + styling + build in one | Leptos (web only), Dioxus (SSR secondary), remaining pieces isolated |
| G2 | **One UI, all targets**, with native GPU rendering (no WebView) on mobile/desktop | Leptos does not leave the web; Dioxus mobile = WebView |
| G3 | Utility-first styles that work both on the DOM and **on native rendering** | Tailwind only exists for web |
| G4 | Dev build disk consumption **controlled by design** (budget, GC, cache) | Cargo enforces nothing; every workspace accumulates GBs |
| G5 | Full HMR in Rust: CSS, templates, and code (subsecond-class) | Dioxus experimental; Leptos recompiles WASM |
| G6 | Direct hardware integration (GPU, sensors, IME, a11y) with documented "thin glue" | only bespoke frameworks |
| G7 | Data cache/PPR with typed, observable semantics | Leptos has Suspense but no cache components |

---

## 2. Personas and jobs-to-be-done

- **P1: indie Rust dev (the owner)**: wants to ship real apps (daemon + UI) without JS, without WebView, without losing Next.js ergonomics; loves performance and hates bloated builds.
- **P2: small team**: needs typed API, auth, DB, cache and simple deploy (single binary).
- **P3: AI agent (Hermes)**: writes/fixes components and routes; needs fast feedback and structured errors (JSON diagnostics, machine-readable overlay).
- **P4: device operator**: Android/iOS/desktop with the same code.

JTBD: "When I start a new app I want `ayas new`, `ayas dev` and to see my idea alive in minutes, without thinking about toolchain, bundler, CSS pipeline or routes."

---

## 3. Principles (design pillars)

1. **One model, many targets.** The same component tree compiles to DOM (wasm), HTML (SSR/SSG) and native GPU (wgpu). A single UI API; the renderer is a trait.
2. **Server-first, progressive enhancement.** HTML by default; interaction only where marked (`#[island]`). "If it does not need WASM, it does not go."
3. **Incremental everywhere.** Render (dirty rects/nodes), build (content-addressed cache), data cache (tags), watcher (debounce, file volume).
4. **Budgets > promises.** Everything has a budget measured in CI: latency, size, memory, disk.
5. **Types end to end.** Routes → params → loaders/actions → responses; typed server fns; a type error = a build error.
6. **Adapters first-class.** The platform "thin glue" lives in its own crates, with a contract (`trait Platform`) and top-level documentation, version and support matrix.
7. **Zero hidden magic.** Conventional over configuration with explicit escape hatches; everything the build does is listable (`ayas explain`).
8. **Direct hardware access.** Native handles exposed (`AndroidApp`, `UIWindow`, `Device`, `Surface`), zero-copy; unsafe only in adapters and auditable.
9. **Determinism.** Reproducible builds; locks; cache keyed by hash; no clock steering outputs.
10. **Executable documentation.** All doc examples compile in CI; migration guides per version.

---

## 4. References and lessons

- **From Next.js / Next 16**: file-system routing with nested layouts; streaming SSR; **Cache Components/PPR** (static shell + dynamic holes); `use cache` + `revalidateTag`; Turbopack file-system cache (persistent, content-addressed); typed routes; metadata API; route handlers; server actions.
- **From Leptos**: fine-grained signals; islands; `server_fn` with codecs; `cargo-leptos` does the pipeline.
- **From Dioxus**: `rsx!`; `dx` CLI; **subsecond** hot-patching (aspirational target); fullstack on Axum; honest multi-platform.
- **From Astro**: islands; "0 JS by default".
- **From SvelteKit/Remix**: loaders/actions per route; flash/redirect in server actions.
- **From Tailwind v4**: CSS-first (`@theme`), Oxide scanner, LightningCSS; the `tailwind` crate 0.7 already exists.
- **From Cargo**: `-Zembed-metadata=no`, dev profiles, `incremental`, `codegen-units`, `--remap-path-prefix`, sccache.

---

## 5. Architecture

### 5.1 Crate workspace

```
ayas/                              # repo umbrella
├── crates/
│   ├── ayas/                     # facade + prelude (re-exports)
│   ├── ayas-elements/            # schema HTML + ARIA (gerado)
│   ├── ayas-reactive/            # signals, scopes, memos
│   ├── ayas-core/                # IR Node, erros, tipos comuns, a11y
│   ├── ayas-macros/              # rsx!, #[server], #[island], #[cache], route!
│   ├── ayas-router/              # scanner file-based, path params tipados, precedence
│   ├── ayas-render-ssr/          # HTML streaming renderer (holes/Suspense)
│   ├── ayas-render-dom/          # patcher DOM + hydration (wasm32)
│   ├── ayas-scene/               # native: estilo → taffy → display list → diff
│   ├── ayas-gpu/                 # backend wgpu/vello (atlas, layers, scheduler)
│   ├── ayas-style/               # utility engine, @theme, tokens, lightningcss
│   ├── ayas-server/              # hyper/axum: SSR, api routes, server fns, SSE/WS, middleware
│   ├── ayas-cache/               # CAS de build (BLAKE3) + manifestos; data cache em runtime
│   ├── ayas-assets/              # assets: hashing, manifest, embeds, compression
│   ├── ayas-build/               # orquestrador de build, cache persistente, budgets
│   ├── ayas-dev/                 # watcher, HMR, error overlay
│   ├── ayas-cli/                 # the `ayas` binary
│   ├── ayas-platform/            # trait Platform + capacidades (input, ime, a11y, fs…)
│   ├── ayas-desktop/             # winit + wgpu (Win/Linux/macOS)
│   ├── ayas-android/             # android-activity + ndk + jni
│   ├── ayas-ios/                 # winit/objc2
│   └── ayas-test-support/        # harness de testes, golden snapshots
├── examples/{hello,blog,islands,desktop-notes,android-demo}/
└── docs/{PRD.md,architecture-review-01.md,decisions.md,dev-charter.md}
```

> Refined graph (v1.1, with layers and dependency law):
> `docs/architecture-review-01.md` §4.1-4.2. Note: `ayas-scene`/`ayas-gpu` split the
> old `ayas-render-gpu`; `ayas-elements` and `ayas-reactive` were born in the review.

### 5.2 Logical layers

```
┌──────────────────────────── ayas (facade) ─────────────────────────────┐
│  app.rs (routes tree)  |  components (*.rs)  |  *.css (tailwind/theme) │
├────────────────────────────────────────────────────────────────────────┤
│ ayas-core: Signal/Resource/View<Target> · Error · RequestCtx            │
├──────────────┬───────────────────────────────┬────────────────────────┤
│ router+macros│  renderers                     │  server                │
│  (file tree) │  ssr → html stream            │  axum/hyper            │
│              │  dom → wasm patch             │  api routes            │
│              │  gpu → wgpu native            │  server fns (RPC)      │
├──────────────┴───────────────────────────────┴────────────────────────┤
│ cache · assets · style · telemetry                                     │
├────────────────────────────────────────────────────────────────────────┤
│ platform adapters: web-browser | desktop | android | ios | edge-wasm   │
└────────────────────────────────────────────────────────────────────────┘
```

### 5.3 The UI model (one tree, three renderers)

```rust
// components (compile to ssr, dom and gpu)
#[island]
fn Counter() -> Node {
    let (count, set_count) = signal(0);
    rsx! {
        <button onclick={move |_| set_count.update(|n| *n += 1)} class="px-4 py-2 rounded-xl bg-primary">
            "Clicks: " {move || count.get()}
        </button>
    }
}
```

- `rsx!` (JSX-like, mirror of the HTML API (D-02)) returns a **concrete IR `Node`** consumed
  by the 3 renderers (HTML stream, wasm DOM patch, GPU scene); no generic trait per renderer.
- **Reactivity**: `Copy` signals (Leptos model) with `Dyn` children; no VDOM. Each `move ||` is a node that updates itself.
- **SSR**: writes HTML in streaming; islands emit hydration markers, props serialized with escaping (`<`, `</script`).
- **DOM**: hydrate without re-render; per-node patch (deterministic ids per slot, review §4.5).
- **Native GPU**: the same tree maps to layout nodes (taffy), style (tokens/CSS-like), and the display list of `ayas-scene`/`ayas-gpu` (dirty rects, layers, glyph atlas).
- **Target differences** live in `ayas-platform` (capabilities): `pointer` vs `touch`, `hover`, safe-area inset, back-gesture, IME, a11y.

### 5.4 Build pipeline (dev and prod)

```
source (rs + css + assets)
   │  ayas-build: grafo de tarefas (DAG) content-addressed
   ├─ rustc server (host)        ──► single binary (embedded assets)
   ├─ rustc wasm32 client        ──► .wasm (wasm-bindgen) + wasm-opt
   ├─ ayas-style: tailwind scan  ──► CSS (lightningcss) + critical CSS
   └─ assets: hash + manifest
   ▼
cache: ~/.ayas/cache/<hash> (CAS, hardlinks, GC por LRU)
project target: <repo>/.ayas/target (ephemeral, budgeted)
```

---

## 6. Functional requirements (FR): executive summary

### Routing (file-based)
- **FR-R1** `app/` with files: `page.rs`, `layout.rs`, `loading.rs`, `error.rs`, `not_found.rs`, `route.rs` (API handler), `middleware.rs`.
- **FR-R2** Dynamic segments `[id]`, catch-all `[...slug]`, groups `(marketing)` without a segment, `@slot` catch-up.
- **FR-R3** Deterministic precedence: static > dynamic > catch-all; conflict = build error with path and line.
- **FR-R4** Typed routes: `#[ayas::route]` generates `Routes::blog_post(id: &str) -> Url`; `ayas generate routes` (optional).
- **FR-R5** Nested layouts with provider inheritance (theme, locale, auth) and per-level error/loading boundaries.
- **FR-R6** `not_found` and `error` defaults + catch (SSR errors no longer leak panics; always 500 with an error reference).

### Rendering & caching
- **FR-V1** Per-route modes: `Static` (build-time), `Server` (SSR streaming), `Spa`/`Client`, `Isr { revalidate }`, `Ppr` (static shell + holes).
- **FR-V2** `#[island]` → only that component goes to WASM (per-island bundle); SSR for the rest.
- **FR-V3** Cache Components: `#[cache]`/`use cache` on functions/components: the key includes arguments + `cache-key`; global scope; `revalidate_tag("tag")`; TTL vs stale-while-revalidate.
- **FR-V4** PPR: shell generated at build; dynamic holes streamed during the request; `<Suspense>` fallback.
- **FR-V5** Cache must be observable: `ayas inspect cache`, headers `x-ayas-cache: HIT|MISS|STALE`, metrics.
- **FR-V6** Metadata: `#[page(meta(...))]` / per-route API; `<title>`, `<meta>`, OpenGraph, canonical; decided before streaming (crawlers).

### Server functions & API routes
- **FR-S1** `#[server]` fn async → POST endpoint (default) with codec (JSON/bincode/postcard) and stable path `/__ayas/fn/<hash>`; the client build replaces the body with a typed HTTP call.
- **FR-S2** API routes: `app/api/users/route.rs` with `pub async fn GET(ctx) -> Result<Json<…>>`; export `POST PUT PATCH DELETE OPTIONS HEAD`.
- **FR-S3** Modular controllers: `#[controller("/v1/users")] impl Users { #[get("/")] fn list… }` with extractors (`Path`, `Query<T>`, `Json<T>`, `Session`, `State<T>`).
- **FR-S4** Middleware: `fn middleware(ctx, next)` in `middleware.rs` or global (`ayas.toml`); documented order (onion model); composable tower layers via adapter.
- **FR-S5** Streaming: first-class SSE and WebSocket with helpers `Sse::new(stream)`, `WsUpgrade`.
- **FR-S6** OpenAPI generated from route/controller types + optional Swagger UI.

### Styling
- **FR-C1** Utility-first: Tailwind v4 classes compiled by the `ayas-style` engine (Rust engine: scanner + `@theme` + `lightningcss`), or the `tailwind` crate 0.7 as an alternative backend.
- **FR-C2** `ayas-style` accepts **existing Tailwind v4 CSS** (`@theme` tokens, `@utility`, `dark:`, `focus:` variants); generates a stylesheet or (native target) a struct style map.
- **FR-C3** Design tokens: `theme.css` → typed `Theme` (`var(--color-primary)`), with fallback to the Orvalho theme.
- **FR-C4** Classes are checkable at build time: unknown class → warning; `--strict-classes` → error.
- **FR-C5** Deterministic purge/scanner (fast; content hash; incremental cache).
- **FR-C6** On native rendering: documented supported subset (flex/grid via taffy; colors; radius; spacing; typography; SDF shadows; state/media variants).

### Dev server
- **FR-D1** `ayas dev`: watcher (configurable debounce) + incremental rebuild; fixed port; errors in HTML overlay + terminal (rustc diagnostics via `--message-format=json`).
- **FR-D2** HMR at 3 levels: CSS (hot swap < 50 ms), templates/views (island rebuild; on native a view reload), Rust server code (restart with preserved state: DB pool, in-memory sessions via hot-state, when possible); native code (optional hot reload via subsecond-class, behind a flag).
- **FR-D3** State: preserve signal state on the client during HMR; re-run only the dirty component.
- **FR-D4** Overscroll/… no; `ayas dev --open` etc.

### Build system
- **FR-B1** `ayas build` → task graph with persistent (content-addressed) cache; hashed outputs; `ayas build --report json`.
- **FR-B2** Profiles: `dev` (fast, debug=0), `ci` (incremental off), `release` (lto, strip, opt-level=3, panic=abort for wasm).
- **FR-B3** **Disk budget**: `ayas doctor` shows top offenders (deps, incremental, build, cache); `ayas clean` with policy; warning/error above the project budget (e.g. 2 GB default, override).
- **FR-B4** External cache: sccache-compatible or own store in `~/.ayas/cache`; LRU GC with global quota (default 10 GB).
- **FR-B5** Deterministic, reproducible build (`--remap-path-prefix`, no timestamps in assets).
- **FR-B6** Cross-compile: `ayas build --target android|ios|linux|macos|windows|web`; delegates to the adapter.
- **FR-B7** "Slim build": any dev build never emits full DWARF by default; `ayas doctor --why <crate>` explains.

### CLI
- **FR-CLI**: `ayas new <name> [--template]`, `ayas dev [--port] [--host]`, `ayas build [--release] [--target]`, `ayas start`, `ayas generate route|controller|component|page`, `ayas doctor`, `ayas clean [--older-than]`, `ayas inspect`, `ayas explain`.

### Platforms/hardware
- **FR-P1** Web: browser (WASM + DOM) and edge (wasm32-wasip1) for optional edge SSR.
- **FR-P2** Desktop: winit+wgpu (Windows/macOS/Linux), menus, shortcuts, URL opening.
- **FR-P3** Android/iOS: native activity, safe-area, back gesture, IME, a11y (accesskit), permissions.
- **FR-P4** Direct access: `platform_handle!()` returning the native handle; hardware APIs (camera, sensors, vibration) via `ayas-platform` with documented fallbacks.

---

## 7. Subsystems: technical detail

### 7.1 Router

- Scanner of `app/`: sorts and builds the tree; validates the layout DAG; associates `loading`, `error`, `not_found` with the segment.
- Matching: priority by (static > dynamic > catch-all) and by number of segments; trailing slash = configurable 308 redirect.
- Query and params: `Params<T>`/`Query<T>` types derived with `serde`.
- `middleware.rs` runs per layout level (e.g. auth in the `(app)` group).
- Optional generation of `routes().blog_post(id)` for type-safe links.
- **Pitfalls**: path traversal with percent-encoding (`%2e%2e`), Windows separators, routes with non-ASCII characters (normalize NFC), case-insensitive collision on macOS, catch-all collisions with statics.

### 7.2 Render modes (per route)

| Mode | When | Pipeline |
|---|---|---|
| `Static` | build-time | HTML rendered at build; served from the manifest |
| `Server` | default | SSR streaming; `<Suspense>`/`<Resource>` |
| `Isr{revalidate}` | mutable content | static revalidated in background |
| `Ppr` | shell + dynamic | static shell; holes filled while running |
| `Client` | SPA | server sends empty shell + wasm |

Hard rules:
- If a `Static`/`Ppr`-shell component reads `cookies`/`headers`/time → **build error** (it cannot be static).
- `#[island]` cannot be children of a static part without passing serializable props (build error with suggestion).
- Stream: the server writes the shell immediately; holes in `<template data-haya>` with `shadowroot`-free (minimal inline `<script>`). Backpressure via `http_body::Body` (poll_frame).

### 7.3 Server functions

- The `#[server]` macro parses the fn: generates (a) an endpoint in the server router; (b) a client stub.
- **Contract**: POST JSON by default; configurable methods; `codec = "json" | "postcard" | "bincode"`.
- **Security**: CSRF via `Origin`/`Sec-Fetch-Site` mandatory by default; `SameSite=Lax` cookies; `#[server(auth = "session")]` injects `Session`; body limit (default 1 MB; override).
- **Serialization**: versioned `Accept`; `x-ayas-version` header of the client build; incompatible = structured 400 (rolling deploy).
- **Errors**: `Result<T, ServerError>` with stable `code`; internal errors never leak details in prod.
- **Response streaming**: `#[server(stream)]` → SSE; upload via multipart streaming.
- **Batching**: calls in the same tick aggregated into one POST (optional; like `@tanstack`); enable only if measured.

### 7.4 Cache & revalidation (Ayas Cache Components)

- Layers: (1) *request memo* per request (dedupe); (2) global *data cache* (in-memory LRU; adapter for redis/postgres); (3) *full route cache* (SSG/ISR/PPR shell).
- API: `#[cache(key = "...", ttl = "1h", tags = ["posts"])]` on functions; `revalidate_tag("posts")`; `revalidate_path("/blog")`.
- Semantics: `stale-while-revalidate` by default for ISR; `cache-hit` headers; explicit `Vary` (cookies/auth never cached by default).
- **Multi-instance**: tag invalidation via pub/sub (redis) with TTL fallback; monotonic per-tag versions to detect staleness.
- **Race / edge cases**: stampede (single-flight per key), cache poisoning (key includes tenant/user where applicable), clock (TTL by `Instant` in-process; cross-instance via timestamp + skew tolerance), error cache (never cache 5xx).
- Observability: `ayas inspect cache` lists keys/tags/TTLs; hit/miss metrics.

### 7.5 Styling (engine)

- `ayas-style`:
  1. **Scanner** of classes in `.rs`/`.css` (token-aware: ignores comments, non-class strings; detects strings in `class=`; support for the `ayas-style!` macro that escapes dynamic classes).
  2. **Theme**: `@theme { --color-primary: … }` → tokens; embedded Orvalho fallback.
  3. **Generator**: Tailwind v4 classes → CSS (via `lightningcss` for parse/minify/prefix); or delegate to the `tailwind` crate; apply `@apply`/`@utility`.
  4. **Output**: hashed `style.css` + per-route critical CSS (extracted from the render) + preload.
  5. **Native**: the same class map → `Style` struct (padding/margin/color/radius/font/layout) for the GPU renderer; classes unsupported on native = build warning (list in docs).
- Variants: `hover:`, `focus:`, `active:`, `disabled:`, `dark:` (Orvalho theme), `sm:/md:/lg:` (breakpoints via taffy constraints), `group-*` (parent state).
- **Edge cases**: dynamically concatenated classes (not detected) → use `ayas-style!` or safelist; utility conflicts (deterministic order by layers); `!important`; a11y variants (`aria-selected`); animations → CSS keyframes (web) / native timeline (GPU); units (rem base 16, DPR).
- Determinism: the CSS is a pure function of the class set + theme; stable hash.

### 7.6 Assets

- `assets/` → hash (FNV/xxh3/truncated SHA256), generated JSON manifest; `asset!("/logo.png")` resolves at compile time to URL+href.
- Images: optional pipeline (resize/avif/webp with the `image`/`ravif` crates); `LazyImage` with LQIP placeholder.
- Embed in binary: `include_dir`-style with compression (brotli/zstd), served with immutable ETag.
- **Edge cases**: cache busting in HTML (do not cache HTML), layout shift (mandatory dimensions on `img`), fonts (subset/w3c-woff2), MIME sniffing, range requests.

### 7.7 Dev server & HMR

1. `ayas dev` starts: watcher (notify crate; debounce 30-100 ms) + build orchestrator + HTTP server (SSR + HMR WS endpoint) + overlay.
2. Invalidation map: file → crate → target (server/wasm/css) → action (restart/hot-swap).
3. **CSS**: incremental re-scan → new `style.css` → push via WS → `<link>` swap (no reload).
4. **View/`island`**: rebuild of the wasm crate (incremental) → module push (`import(url+hash)`); state preserved by re-running the handlers on existing nodes.
5. **Server code**: binary rebuild (incremental) → **server restart with hot-state** (re-binds TCP sockets; DB pools recreated; sessions in `HotState` preserved) → browsers reconnect to the WS.
6. **Errors**: rustc JSON diagnostics → overlay with file/line (clickable) + snippet; SSR error → error page preserving the stack (dev only).
7. **Native**: binary rebuild; `subsecond`-class hot-patching behind a flag (experimental); fallback: restart (app state in a dev session file).

**Edge cases**: save storms (atomic rename) → debounce + coalescing; `.gitignore`-like ignore (target/.ayas/…); missing file (deleted route) → route disappears without a full restart; port in use → clear message + `--port`; Linux inotify watch limit; macOS FSEvents; Windows ReadDirectoryChangesW (long paths).

### 7.8 Build system (slim, incremental)

**Orchestration**: task graph (nodes: rustc-server, rustc-wasm, style, assets, link/copy) with fingerprints (inputs hash + env + flags + toolchain version). Cache in `~/.ayas/cache` (CAS) and the workspace `target`.

**Profiles** (proposed defaults, measured in §8):

```toml
# Ayas generates this automatically if the project has no [profile.*]
[profile.dev]
debug = 0            # no DWARF; line-tables only with --debug-info
incremental = true
codegen-units = 256

[profile.ci]
inherits = "dev"
incremental = false
debug = 0

[profile.wasm-dev]
inherits = "dev"
opt-level = 0

[profile.release]
lto = "thin"
codegen-units = 1
strip = "symbols"
panic = "abort"
opt-level = 3
```

- **Disk budgets**: `.ayas/target` ephemeral (default cap 1.5 GB per project; warn 1 GB) + global `~/.ayas/cache` (default 10 GB, LRU).
- **`ayas doctor`**: table per directory (deps/incremental/build/bin) + top 20 crates by size + suggestions (e.g. `debug=0` already active; `-Zembed-metadata=no` on nightly; remove `target`).
- **`ayas clean`**: `--all`, `--older-than 7d`, `--cache`.
- **Linker**: prefer `mold` → `lld` (rust-lld) → GNU ld; autodetect.
- **`cargo-hakari`-like**: consolidate duplicate workspace features to reduce rebuilds and bloat (optional, `ayas build --unify-features`).
- **Remote cache** (optional): sccache/GHA cache end to end; fingerprints include `--remap-path-prefix` for portability.
- **Reproducibility**: `SOURCE_DATE_EPOCH`; stable manifest ordering; no embedded `SystemTime::now()`.

### 7.9 Platforms and hardware

| Target | Renderer | Window/loop | Thin glue (crate) |
|---|---|---|---|
| Web browser | DOM (wasm) + hydration | browser | `ayas-render-dom` |
| Desktop | wgpu (Vulkan/Metal/D3D12/GL) | winit | `ayas-desktop` |
| Android | wgpu (Vulkan) | android-activity | `ayas-android` (ndk/jni) |
| iOS | wgpu (Metal) | winit/objc2 | `ayas-ios` |
| Edge wasm | SSR wasm32-wasip1 | n/a | `ayas-adapter-edge` |

- `Platform` interface: `window()`, `input()`, `ime()`, `clipboard()`, `haptics()`, `a11y()`, `fs()`, `notify()`; capabilities (`capabilities()`) used by `#[cfg(feature)]`-like.
- **Escape hatch**: `ayas_platform::raw()` returns native handles (e.g. `AndroidApp`, `UIWindow`, `wgpu::Device`); documented per platform with an example.
- **A11y**: `accesskit` (desktop/android 0.10/ios 0.3): mandatory in the native MVP for the "real app" path.
- **IME/text input**: Android `InputConnection` (JNI); iOS `UITextInput` (objc2); desktop via winit IME.
- **iOS build**: macOS only (Xcode): documented as a CI limitation.

### 7.10 Observability

- Build: per-task timings, JSON report, `ayas doctor`, `--trace`.
- Server: `tracing` + `tower-http::TraceLayer`; request correlation; dev `Server-Timing` header.
- UI: frame counters, dirty-rect area, glyph cache hit rate (optional dev overlay).

---

## 8. The storage problem (deep dive)

### 8.1 Where the disk goes (measured)

Real project (Kelor, 1.4 GB): `deps/` 767 MB (all dependency crates compiled with debuginfo+incremental), `incremental/` 416 MB (incremental compilation artifacts), `build/` 157 MB (build script output), binaries 26 MB.
Axum mini-app (271 MB default; deps ≥90 %).

Factors: (a) DWARF debuginfo is huge; (b) incremental compilation stores state per crate/unit; (c) duplicated `.rmeta` ↔ `.rlib` metadata; (d) each dependency compiled per profile/target; (e) semi-cold builds from the lack of a unified profile; (f) test artifacts; (g) `target/` from several branches in the same checkout.

### 8.2 Levers and expected gains

| Lever | Effect | Cost |
|---|---|---|
| `debug = 0` on dev (Ayas profile) | **-44 %** (measured: 271→153 MB) | no source-level debug (ok in dev; use `line-tables-only` when backtraces are needed) |
| `debug = "line-tables-only"` | -19 % (measured: 219 MB) | only lines in backtraces |
| `-Zembed-metadata=no` (nightly) | -5 to -33 % (Rust blog 2026) | nightly; experimental |
| `incremental = false` for CI | -30 to -50 % of `incremental/` | CI recompiles more |
| `sccache` / shared CAS cache | avoids recompiling deps across workspaces | external dependency; maintenance |
| `cargo-hakari` (workspace-hack) | less feature duplication → less compilation | extra generated file |
| `ayas clean --older-than` / LRU GC | caps at the quota | policy to define |
| split workspace into stable crates | smaller rebuilds, reusable artifacts | discipline |
| `strip = "symbols"` (release) | binaries -60-80 % | n/a |

### 8.3 Ayas design for disk

1. **Ayas dev profile**: `debug = 0`, `incremental = true`, `codegen-units = 256`, `opt-level = 0`. Env override `AYAS_DEBUGINFO=line-tables|full`.
2. **Per-project `.ayas/target`** with a **budget**: warn 1 GB, cap 1.5 GB (configurable); when exceeded: `ayas doctor` suggests and `ayas dev` warns (does not block).
3. **Global cache** `~/.ayas/cache` (CAS by artifact hash; hardlinks into the project) with LRU GC (default 10 GB). Advantage: two projects with the same deps do not duplicate 2×.
4. **`ayas doctor`**: per-folder table, top crates, and "why" (`ayas explain --crate proc-macro2`).
5. **`ayas clean`** with policies and safety (never deletes `~/.ayas/cache` without `--cache`).
6. **Slim WASM**: `wasm-opt -Oz`, `panic=abort`, `lto=true`; per-version wasm-bindgen cache (avoid wasm-bindgen version mismatches → known build error).
7. **Feature unification** (`ayas build --unify-features`) and generated **workspace-hack**.
8. **Fast linker** (mold/lld) and `rust-lld` on cross.
9. **CI**: `ayas build --profile ci` (incremental off) + optional sccache; `.ayas/cache` cached between jobs.

### 8.4 Acceptance criteria

- Template project `ayas new blog` → cold `ayas dev`: target ≤ 1.0 GB; warm (edit a view): ≤ 2 s; `ayas build --release`: target ≤ 0.8 GB.
- `ayas doctor` shows ≥ 90 % of the space in **named categories**.
- Budget enforcement: writing 2 GB is impossible without `AYAS_NO_BUDGET=1` (the build fails with instructions).

---

## 9. Edge case catalogue & problems (to address in design)

### 9.1 Router
- Precedence of statics vs dynamics vs catch-all; conflicts → build error.
- URL-encoded `%2e%2e`, double slashes, empty `?query`, `+` vs `%20` (form vs path).
- Unicode NFK vs NFC in paths (macOS); case-insensitivity (macOS/Windows FS).
- Trailing slash (308) and `index`; `.well-known` + `robots.txt` (served before the router).
- HEAD/OPTIONS and CORS preflight; disallowed methods → 405 with `Allow`.
- Route groups without a segment; shared layouts; nested 404.
- Routes colliding with `public/` files.
- Typed params: invalid `i64` → 400 (not 500); empty catch-all (`/a` vs `/a/`).
- i18n prefix (`/[lang]`) and locale detection (Accept-Language): via middleware, not magic.
- Rewrites/redirects in config: loops → detect (limit 5) and build error.

### 9.2 SSR / streaming / hydration
- Hydration mismatch (server vs client): in dev → fatal error with diff; in prod → recover + log.
- Escaping of serialized props (`<`, `</script`, `<!--`, U+2028/2029): the classic SSR XSS vector.
- Streaming: slow client → backpressure; client closes → abort tasks (drop guard); per-request timeout.
- Out-of-order Suspense orders: the hydration script must resolve them without blocking.
- `<Suspense>` inside `<table>`/`<select>` (invalid HTML): document / disable.
- Cookies/`headers()` read in a static shell → build error (classify `dynamic` automatically).
- Metadata/`<title>` after the flush → use separate `metadata`; crawlers do not run JS.
- 103 Early Hints; HTTP/1.1 chunked vs HTTP/2; streaming compression (zstd).
- Multiple Set-Cookie; Vary: Accept-Encoding; ETag and proxy caches.
- Panic in render → 500 (dev: stack; prod: error id).
- SSR of components with random/time state → the build must fail on `Static`.
- `<form>` without JS: server actions need a fallback to plain POST (progressive enhancement).

### 9.3 Server functions / API
- CSRF: validate `Origin`/`Sec-Fetch-Site`; SameSite; optional double-submit token.
- Authentication: session vs bearer; scopes; 401 vs 403; never trust client headers (`X-Forwarded-*`) unless behind a trusted proxy.
- Large/aborted payload → body limits and multipart streaming.
- Serialization: client/server version mismatch (rolling deploy); serde enums (tag/untagged); NaN in JSON.
- Timeouts (request, body, idle keep-alive); graceful shutdown (drain connections, SSE notified).
- Cancellation: dropping the handler future → transaction rollback (RAII guard).
- Rate limiting and brute forcing; blowfish? via middleware.
- SSE/WS behind proxies (buffering), heartbeats, reconnection with Last-Event-ID (SSE) and backoff.
- OpenAPI drift: generate and test contracts in CI.
- Blocking: CPU/sync operations in `spawn_blocking`; pool starvation (SQLx pool size vs cpu).
- SQLite: WAL, single-writer; NFS locks (avoid).
- Typed errors: `thiserror` + stable codes; do not leak `sea_orm` errors.
- `Content-Type` checking; charset (UTF-8); BOM rejected.
- Cookie parsing: duplicates; `__Host-` prefix; Path/Domain; Secure.

### 9.4 Build / HMR / disk
- Wrong fingerprint invalidation (cargo incremental vs own cache) → stale build served; mitigation: version the cache schema and include rustc/cargo/ayas in the hash.
- `target/` shared between processes (cargo locks): `ayas dev` = single build process per workspace.
- Wasm vs host targets in the same workspace: feature unification (resolver v2 vs v3): mutating features per target can resurface.
- Paths with spaces/accents/emojis (Windows/macOS): FS functions with Path (not str).
- Windows `MAX_PATH` and file locks (a running process holds the binary): copy before executing.
- Watch storms (atomic editor saves); build-generated files in watched directories (loop) → ignore `.ayas/`.
- inotify limits (fs.inotify.max_user_watches) → clear message.
- Rebuild loop from a generated `ayas.toml`; lockfile.
- Determinism: `SOURCE_DATE_EPOCH`, `--remap-path-prefix`, avoid `target` paths in the binary.
- `wasm-bindgen` version (cli vs crate) mismatch → clear build error with versions.
- `wasm32-unknown-unknown` without std features (temp, time): polyfills / document (`js-sys`).
- Linker OOM on small ARM; parallelism and jobs (RAM~linker).
- Corrupted cache (crash midway) → verify hash; atomic write (tmp+rename).
- CI without cache (5-15 min builds): template with cache; or use sccache.

### 9.5 Styling
- Dynamic classes (`format!("text-{}", color)`) not detected → `ayas-style!` or safelist.
- `@apply` in user CSS; order/cascade; specificity; `!important`.
- Nested/arbitrary variants (`[&>*]:p-2`), with a comma interpreted (escape).
- Arbitrary values (`w-[calc(100%-1rem)]`): parsing; CSS escape.
- Fonts (woff2 subset), `font-display: swap` (CLS), rlx/vw units.
- Dark mode: `dark:` per class vs `prefers-color-scheme`; Orvalho tokens; theme flash (inline script).
- Critical CSS generation and inconsistency with HMR.
- Native: unsupported classes (warning), pseudo-classes, `position: absolute` and scroll container (taffy does not scroll: own layer), animations (own timeline), text-shadow vs SDF.
- RTL: logical `ms-`/`me-`; `dir=rtl`.
- Print/`@media print` → web yes, native ignores.

### 9.6 Native (GPU / platform)
- Device/surface loss (Android rotation, background): recreate pipelines and atlas.
- Suspend/resume lifecycle; save state.
- IME (composition, selection, virtual keyboard covering the input, `adjustResize`).
- Density/DPI, safe-area, notch.
- A11y (focus order, announcements, semantic nodes).
- Back gesture (Android predictive); desktop keyboard shortcuts.
- GPU memory (large textures); atlas eviction; OOM on iOS.
- Frame pacing: 60/90/120 Hz; jank; suspended animations in background.
- System vs embedded fonts; per-glyph fallback (CJK, emoji).
- Bidi text (Arabic/Hebrew) and complex shaping (Devanagari) → parley.
- Physical + soft keyboard; composition; autofill.
- Runtime permissions (notification, location, camera) and callbacks.
- Multi-window/split-screen; orientation; foldables (dynamic size).
- Color correction (HDR): ignore in v1.

### 9.7 Security
- XSS via SSR (escaping by default, explicit `raw_html!`).
- CSRF (server fns), SSRF (server-side fetch: allowlist/deny private ranges), open redirect.
- Path traversal in static and assets (`..`, symlinks).
- Deserialization: limits, `#[non_exhaustive]`, reject unknown fields? (config).
- Generated CSP (nonce for inline hydration scripts); `X-Frame-Options`/frame-ancestors.
- Secrets: never embed in wasm/hydration; `env!` only on the server; build error if `#[server]` exposes a client type.
- Rate limit; cache abuse (keys with user input, cache poisoning).
- Supply chain: `cargo-deny` (licenses, advisories), `cargo audit`, SBOM.

---

## 10. Non-goals (v1)

- WebView web rendering on native (rejected on purpose).
- JS as a first-class language (only point interop in wasm-bindgen).
- RSC/Server Components with dual JS semantics: replaced by `#[island]` + `#[server]`.
- Hot-patching native code in production.
- Multi-tenant SaaS platform (it is a framework, not hosting).
- iOS support on Linux CI.
- CMS, admin UI, complete auth provider (only primitives + recipes).

---

## 11. Performance budgets (NFR)

| Metric | MVP target | 1.0 target |
|---|---|---|
| Cold build (`ayas new` template, CI) | ≤ 90 s | ≤ 45 s |
| Incremental rebuild (1 view) | ≤ 3 s | ≤ 1 s |
| CSS HMR round-trip | ≤ 100 ms | ≤ 50 ms |
| Server binary (release, without assets) | ≤ 20 MB | ≤ 12 MB |
| Simple island WASM (gzip) | ≤ 120 KB | ≤ 60 KB |
| Dev target (template) | ≤ 1.5 GB | ≤ 800 MB |
| SSR p50 local latency | ≤ 15 ms | ≤ 5 ms |
| TTFP static shell | ≤ 50 ms | ≤ 30 ms |
| Browser fingerprint | ≤ 25 ms | ≤ 15 ms |
| Idle server RSS memory | ≤ 25 MB | ≤ 15 MB |

Gate: benchmarks in CI (merge criterion); `ayas doctor` shows the numbers.

---

## 12. Roadmap and MVP scope

| Phase | Deliverable | Exit criterion |
|---|---|---|
| **M0: spike (1-2 wk)** | minimal `ayas-router` + `rsx!` + SSR string + `ayas-style` (Tailwind subset) + `ayas-server` (axum) + 1 `hello` template | `ayas new hello && ayas dev` serves styled HTML |
| **M1: core** | full file routing; `#[island]` + wasm hydration; `#[server]`; SSG; request cache; assets manifest; `ayas build` | blog template with 3 pages (static+islands+server fn) |
| **M2: fullstack** | API routes/controllers + extractors; middleware; SSE/WS; Cache Components (PPR/ISR); revalidate; OpenAPI | Todo API with CRUD, cache and SSE |
| **M3: slim build & DX** | `ayas doctor`, budget, GC, CAS cache; slim dev profile; error overlay; CSS/view/server HMR | target ≤ 1.5 GB template; HMR < 1 s; doctor |
| **M4: native** | `ayas-scene` + `ayas-gpu` (vello/wgpu) + `ayas-desktop` + exemplar app; a11y from the MVP | native notes app on Linux; same `rsx!` |
| **M5: mobile** | `ayas-android` (redroid15 on CI), then `ayas-ios` | demo apk with native UI |
| **M6: 1.0** | stable API freeze; docs; migration; benchmarks; release | Semver 1.0 |

---

## 13. Risks and mitigation

| Risk | Prob. | Impact | Mitigation |
|---|---|---|---|
| Scope creep (it is a whole ecosystem) | High | High | narrow milestones; publish crates marked experimental; do not start with mobile |
| Wasm compile time & size | Medium | Medium | islands; lto; cache; budgets in CI |
| SSR vs DOM divergence (hydration) | High | High | one model; golden tests; dev error; shared serializer |
| Complex Rust HMR | High | Medium | phased: CSS → templates → stateful server restart → experimental hot-patch |
| Cache invalidation bugs | High | High | explicit cache key + tags; tests; diagnostic headers |
| Rust evolution (nightly APIs) | Medium | Low | pinned toolchain; do not depend on unstable features |
| iOS support requires a Mac | Certain | Medium | explicit timeline; optional Mac CI |
| Compile performance | Medium | High | profiles, cache, less feature unification, mold/lld, cranelift when stable |
| Competition with Leptos/Dioxus | High | Medium | differentiators: fullstack + native without WebView + styling + slim build |

---

## 14. Decisions taken (2026-12-27)

The 10 questions were answered by the owner; full text in **`docs/decisions.md`**
(D-01…D-14) and architectural impact in **`docs/architecture-review-01.md`**.

1. Names: binary `ayas`, crate `ayas-cli`; repo `arcane-D7/ayas` (created); crates `ayas-*`.
2. View: `rsx!` JSX-like (angle brackets), mirror of the HTML API; `.rsx` as optional sugar.
3. Server: axum behind the `ayas-server` facade.
4. Styling: own engine compatible with Tailwind v4 + `StylePlugin` (Rust) and `@utility` (CSS).
5. Codec: JSON by default; pluggable codecs; TOML config.
6. Cache: CAS + semantic manifests (Merkle), global cross-project store.
7. Renderer: custom (`ayas-scene` + `ayas-gpu`), vello as the first rasterizer.
8. A11y: from the MVP.
9. License: MIT OR Apache-2.0.
10. Monorepo `arcane-D7/ayas`; DSL/scripting out of v1 (`ayas-script` in the future).

---

## Appendix A: measurements (OCI ARM VM, rustc 1.95.0)

```
$ cargo build                    # default dev
Finished `dev` profile ... 47.15s        target: 271M
$ CARGO_PROFILE_DEV_DEBUG=0 cargo build
Finished `dev` profile ... 39.89s        target: 153M
$ CARGO_PROFILE_DEV_DEBUG=line-tables-only cargo build
Finished `dev` profile ... 41.73s        target: 219M
$ touch src/main.rs && CARGO_PROFILE_DEV_DEBUG=0 cargo build
Finished `dev` profile ... 0.69s
Kelor workspace: target/debug = 1.4G (deps 767M / incremental 416M / build 157M)
```

## Appendix B: sources

- Rust blog, "Experiment in reducing target directory size on nightly" (2026-08-18): https://blog.rust-lang.org/inside-rust/2026/08/18/reducing-target-dir-size-on-nightly/
- Rust Project Goals 2026, "Target directory size reduction": https://goals.rust-lang.org/2026/target-dir-size.html
- The Cargo Book, "Optimizing Build Performance": https://doc.rust-lang.org/cargo/guide/build-performance.html
- Next.js 16 blog (2025-10-21): https://nextjs.org/blog/next-16 ; `cacheComponents` docs (2026-10): https://nextjs.org/docs/app/api-reference/config/next-config-js/cacheComponents
- Coldforge, "Leptos vs Dioxus" (0.8.23 / 0.7.10): https://coldforge.app/compare/leptos-vs-dioxus
- "Dioxus vs Yew vs Leptos in 2026": https://pistack.xyz/posts/2026-08-29-dioxus-vs-yew-vs-leptos-rust-wasm-frameworks-comparison
- Leptos book, islands: https://book.leptos.dev/islands.html
- Tailwind CSS v4 + Oxide + LightningCSS (2026): https://anhtu.dev/tailwind-css-4-and-the-oxide-engine-when-a-css-framework-is-rewritten-in-rust-1094
- crates.io: tailwind 0.7, lightningcss, tailwind-embed, tailwind-typed, tailwind-variants (checked 2026-12-27)
- Rust docs: `-Zembed-metadata`, Cargo profiles; the `subsecond` crate (Dioxus hot-patching, experimental).

## Appendix C: glossary

- **Shell / PPR**: pre-rendered (static) HTML with holes filled during the request.
- **Island**: interactive component that goes to WASM; the rest is plain HTML.
- **Server fn**: Rust function that runs on the server and is called from the client with types.
- **Cache Components**: per-component/function cache API with tags and revalidation (Next 16).
- **Dirty rect / node**: the region/node that changed and only that is redrawn.
- **CAS**: content-addressed storage (cache keyed by content hash).
