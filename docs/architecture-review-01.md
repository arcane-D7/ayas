# Ayas: architecture review #1

| | |
|---|---|
| **Status** | Draft v1.0, pending owner review |
| **Date** | 2026-12-27 |
| **Baseline** | `docs/PRD.md` v0.1 + `docs/decisions.md` (D-01…D-14) |
| **Author** | Hermes (ArcaneD7 agent) |
| **Verdict** | PRD is solid; 9 changes recommended before M0 (see §0) |

---

## 0. TL;DR: verdict and recommended changes

PRD v0.1 is consistent with the state of the art (Dec 2026) and the owner's decisions
don't contradict it. What's missing is **closing the boundaries** before writing code:
three areas (view/hydration model, style engine, cache) have too little detail to avoid
rework.

| # | Change | Where |
|---|---|---|
| C-01 | Add `ayas-elements` (HTML+ARIA schema) and `ayas-reactive` (signals) as L0 crates | §4.1 |
| C-02 | Replace "`impl View` per renderer" with a **concrete IR** (`Node`) shared by the 3 renderers | §4.4 |
| C-03 | Fix the **hydration contract**: deterministic ids per slot + mismatch rule | §4.5 |
| C-04 | `ayas-server`: axum **private**; the public API only speaks `http` (re-exported) + own types | §4.6 |
| C-05 | CSS engine: written compatibility matrix + Tailwind CLI as CI oracle + v1 cut | §4.7 |
| C-06 | Cache: BLAKE3 CAS + Merkle manifests + SQLite index; start with `sccache` for Rust deps | §4.8 |
| C-07 | `ayas dev`: supervision with **socket handoff** + drain + hot state in a file | §4.9 |
| C-08 | Split the native renderer into `ayas-scene` (pure, testable headless) + `ayas-gpu` (wgpu) | §4.11 |
| C-09 | Development charter **mechanically enforced** (`xtask`) | §4.12 + `dev-charter.md` |

M0 keeps **9 seed crates + facade** (instead of 19): `ayas-elements`, `ayas-reactive`,
`ayas-core`, `ayas-macros`, `ayas-render-ssr`, `ayas-router`, `ayas-style`, `ayas-server`,
`ayas-cli`, `ayas`. The 10-PR plan is in §5.

---

## 1. Scope and method

Inputs: PRD v0.1 (656 lines, 18 sections), the owner's answers to the 10 open questions
(`docs/decisions.md`, D-01…D-14), December 2026 research (§2), and the measurements
already done on the VM (PRD Appendix A).

Method: (a) validate the decisions against the state of the art; (b) look for design
flaws and uncovered edge cases; (c) restate the architecture around the decisions; (d)
propose the M0 implementation plan at PR level.

---

## 2. Research: what changed since PRD v0.1

### 2.1 View syntax: what exists

- **Leptos `view!`**: Rust macro, native `if`/`for` inside the markup, no HTML
  vocabulary at the syntax level.
- **Dioxus `rsx!`**: JSX-like: `<div class: "x">`, typed attributes (the crate
  `dioxus-html` validates each attribute per tag), `if` in attributes, raw attributes in
  quotes (`"data-count": "1"`), `onXYZ` events with closures, spreads (`..attrs`),
  fragments, iterators with `key`. Global attributes come via extension traits.
- **Yew `html!`**: JSX with angle brackets (`<div>…</div>`) inside a Rust macro.

Conclusion: the proc-macro angle-bracket parser is viable (Yew), and element→attribute
validation by schema is viable and already proven (Dioxus). We adopt the JSX form
(Yew) + data-schema validation (Dioxus) + a single `ayas-elements` schema
(WHATWG HTML + WAI-ARIA). `rsx!` returns a concrete IR (not an associated type).

### 2.2 Accessibility and the HTML → platform mapping

- W3C **Core-AAM** defines the mapping tables from WAI-ARIA roles to the native
  accessibility APIs; it is the source of truth for "which role does this element have".
- **AccessKit** (`Role` schema + `Node` properties) has adapters for winit, Android, and
  iOS; it is the natural target for native platforms. In the browser, the real DOM already
  produces the native tree (our job is only to write correct HTML).

Conclusion: a single schema (`ayas-elements`) feeds (1) `rsx!` validation, (2) the
implicit-role mapping in `ayas-core::a11y`, (3) the AccessKit adapter. So there is no
second table of truth, which was the risk of "a11y from the MVP".

### 2.3 Tailwind v4: the surface we have to cover

v4 is **CSS-first**: `@theme` (tokens), `@utility` (static and functional, with
`--value()`/`--modifier()`, `--default()`), `@custom-variant`, `@apply`, `@import
"tailwindcss"` (preflight), `@source`/`@source inline()` (safelist). Legacy JS plugins only
via `@plugin "pkg"` (compatibility layer). No mandatory JS config in v4.

Conclusion: a "v4-compatible" engine is **a CSS parser + a utility grammar**; the
extension point is CSS-first (`@utility`/`@custom-variant`), with a Rust trait
`StylePlugin` for what CSS can't express (the native style map).

### 2.4 Server: axum vs actix (2026)

- 2026 comparisons put **actix-web** ahead in raw throughput, with **axum** very close
  (on the order of a few %), better ergonomics, and the tower ecosystem.
- axum is the default choice for new APIs in 2026.

Conclusion: axum behind a facade remains the right proposal for "lowest hardware cost
with the best stability": CPU cost differs little; the gain is in tower (limits, timeouts,
tracing) and in not maintaining a custom HTTP stack.

### 2.5 Build cache: state of the art

- **Cargo** has a 2026 goal for a **cross-workspace** cache (2025: target-dir split into
  `artifact-dir` and `build-dir`; layout reorganized per build unit; nightly in 2026,
  layout stabilization pending).
- **sccache**: `RUSTC_WRAPPER`, local cache on disk/S3/GHA; handles the Cargo build-dir;
  mature.
- **kache** (open source, 2026): `RUSTC_WRAPPER` with BLAKE3 content-addressing,
  hardlinks/reflinks, and S3 sync; it proves the CAS model works for rustc artifacts.

Conclusion: don't fight Cargo. `ayas-cache` covers **everything Cargo does not cover**
(CSS, WASM bundling, assets, route manifests, generated code) and, for Rust dependencies,
wraps the existing **sccache** (`RUSTC_WRAPPER`, with `SCCACHE_DIR` in the global store);
the own `ayas-rustc` wrapper waits until the Cargo cache stabilizes.

### 2.6 Renderer pieces (versions already verified in the PRD)

`wgpu 31.0.1`, `vello 0.12.1`, `vello_hybrid 0.2.0`, `vello_cpu 0.5.0`, `taffy 0.17.0`,
`parley 0.14.0`, `accesskit_android 0.10.0`, `accesskit_ios 0.3.0`, `accesskit_winit 0.34.3`,
`winit 0.30.13`, `android-activity 0.6.2`, `objc2-ui-kit 0.3.2`. Conclusion: the tuning is
in the scene graph, diff, atlas, and scheduler, not in the GPU abstraction. `vello` sits
behind a `trait Rasterizer`.

---

## 3. Findings on PRD v0.1

### F-01 (High): 19 crates in M0 is too much surface

The PRD lists 19 crates without saying which exist in the first milestone. Each crate is a
`Cargo.toml`, a public API, CI, docs, and a version. **Recommendation:** seed of 9 crates
+ facade (§4.1); the rest are born when their first use exists (rule: "a crate is born in
the PR that uses it").

### F-02 (High): `impl View` per renderer explodes compile time

"One `view!` tree → 3 renderers" as a generic trait (associated per renderer) forces
monomorphizing the whole `rsx!` three times and locks the API to the renderer types.
**Recommendation:** shared concrete `Node` IR (Rc + enum); renderers consume `&Node`
with an `Iterator` of dynamic nodes; `rsx!` is *not* generic.

### F-03 (High): the hydration contract is unspecified

The PRD says "SSR … hydration" but defines neither node identity nor what counts as a
mismatch. **Recommendation:** slot ids generated at compile time (hash of file/line/col +
position), markers `data-ay="<id>"`; rule: in dev, mismatch = error with a diff; in prod,
subtree replacement + log. §4.5.

### F-04 (Medium): macros and schema

`ayas-macros` must be a **pure proc-macro** (only `syn`/`quote`/`proc-macro2` +
`ayas-elements` as data; never depend on runtime crates) and resolve the crate path via
`proc-macro-crate` (so it works with renames). Errors as `syn::Error` + spans;
`trybuild` tests with message snapshots.

### F-05 (High): the server facade boundary is not closed

The PRD says "axum behind a facade" but not what the public API may expose.
**Recommendation:** public types = `ayas::http::{Method, StatusCode, HeaderMap, Request,
Response, Body}` (re-export of the `http`/`http-body` crate as vocabulary) + own types;
`axum`, `tower`, `hyper` stay `pub(crate)`. Escape hatch: the `axum-compat` feature.

### F-06 (High): the CSS engine is the biggest uncertainty

"Tailwind-v4-compatible" without a compatibility matrix is an invitation to promise the
world. **Recommendation:** a written matrix (tokens, core utilities, variants, arbitrary
values, preflight, `@apply`), contract tests against the official CLI (oracle, CI-only),
and an explicit cut of what stays out of v1 (§4.7).

### F-07 (Medium): the 600-line rule needs mechanical enforcement

A rule without a gate is a suggestion. **Recommendation:** `cargo xtask lint` fails if a
hand-written file exceeds 600 lines; exception only with an `@generated` header.
Generated files (`ayas-elements` tables) are marked and don't count.

### F-08 (High): the cache model has neither layout nor policy

The PRD says "CAS, LRU, quota". Missing: which keys, which files, which index, which
concurrency, who deletes. **Recommendation:** §4.8 (BLAKE3 + zstd + SQLite WAL + hardlink/
reflink + quota-based GC with per-project `refs`; per-file lock; atomic writes).

### F-09 (Medium): "hot-state restart" without a mechanism

Restarting the dev server without dropping connections needs an inherited socket;
preserving state needs somewhere to store it. **Recommendation:** supervisor + descriptor
passed via SCM_RIGHTS (Unix) / duplicated handle (Windows); drain with a deadline;
`HotState` serialized to `.ayas/dev/hotstate.bin` (postcard), dev only.

### F-10 (Medium): the native renderer must be testable without a GPU

If `ayas-render-gpu` is a wgpu monolith, CI has no tests without a driver.
**Recommendation:** split `ayas-scene` (taffy layout + display list + diff; headless
tests, no GPU) from `ayas-gpu` (backend). Display list snapshots (insta) and image
snapshots in a single job with lavapipe when available.

### F-11 (High): a11y as a gate, not as an intention

Without a schema and tests, "a11y in the MVP" becomes debt in the first sprint.
**Recommendation:** `ayas-elements` includes the implicit role + ARIA attributes allowed
per role; `ayas lint a11y` (dev) and a snapshot test of the `a11y` tree in
`ayas-test-support`; M1 exit criterion: "every interactive element has an accessible name".

### F-12 (Medium): hydration payload security and CSP

The PRD mentions escaping but not the model. **Recommendation:** props serialized only
with `serde_json` + escaping of `<`, `/`, U+2028/2029; a per-response nonce for hydration
scripts; CSP by default (`default-src 'self'`); `#[server]` CSRF via `Origin`/
`Sec-Fetch-Site` by default; no secret crosses the client build (the macro fails
if a `#[server]` fn uses a type marked `server-only`).

### F-13 (Low): versioning/release and MSRV

**Recommendation:** D-12/D-13 (pinned stable, MSRV = stable-2, edition 2024, single
workspace version 0.x, `CHANGELOG.md` required in PRs with a public change).

### F-14 (Medium): the platform capabilities model is undefined

`Platform` has a list of methods but no contract for "what is available".
**Recommendation:** `Capabilities { touch, pointer, hover, ime, a11y, back_gesture,
safe_area: bool/… }` returned at runtime and reflected in features; the core never has
`cfg(target_os)`; only adapters do.

---

## 4. Architecture v1.1 (refined)

### 4.1 Layered crate graph

| Layer | Crate | Responsibility | Depends on |
|---|---|---|---|
| L0 | `ayas-elements` | generated schema: HTML elements, attributes, implicit roles, ARIA, events | none |
| L0 | `ayas-reactive` | signals (`Copy`), scopes/owners, memos, effects | none |
| L0 | `ayas-core` | `Node` IR, `Attr`, `Listener`, `Key`, ids, errors, `a11y` model | elements, reactive |
| L0 | `ayas-platform` | `Platform` + `Capabilities` traits (no OS code) | none |
| L1 | `ayas-macros` | `rsx!`, `rsx_file!`, `#[server]`, `#[island]`, `#[cache]` | elements (data) |
| L1 | `ayas-router` | file-based scan, match, typed paths | core |
| L1 | `ayas-render-ssr` | streaming HTML, escaping, holes, markers | core |
| L1 | `ayas-render-dom` | DOM patcher + hydration (wasm32) | core |
| L1 | `ayas-scene` | style → taffy → display list → diff (headless) | core |
| L1 | `ayas-gpu` | wgpu backend: pipelines, atlas, layers, scheduler | scene, platform |
| L1 | `ayas-style` | scanner, `@theme`, utility grammar, CSS emit, native map, plugins | none |
| L1 | `ayas-primitives` | headless UI primitives: contracts, focus, keyboard, aria, data-state (no CSS) | core, elements, reactive |
| L1 | `ayas-cache` | BLAKE3 CAS, Merkle manifests, SQLite index, GC | none |
| L1 | `ayas-assets` | asset pipeline, manifest, hash, embed | cache |
| L2 | `ayas-server` | axum facade: SSR, API routes, server fns, SSE/WS, middleware | core, router, render-ssr, cache, assets |
| L2 | `ayas-mcp` | dev MCP endpoint + `ayas mcp` stdio bridge + docs index for agents | core, router |
| L2 | `ayas-build` | build orchestration, route codegen, profiles, doctor | cache, style, router |
| L2 | `ayas-dev` | watcher, HMR, overlay, supervisor | build, server |
| L2 | `ayas-cli` | the `ayas` binary | build, dev, server |
| L2 | `ayas` | facade + prelude (feature-gated) | core, macros, render-ssr, server, render-dom |
| L2 | `ayas-native` | shared native host core: focus, text edit, shortcuts, menus, overlay, a11y mapping, damage render | core, scene, gpu |
| L3 | `ayas-desktop` | winit + wgpu host | gpu, platform |
| L3 | `ayas-android` | android-activity + ndk + jni host | gpu, platform |
| L3 | `ayas-ios` | objc2 host | gpu, platform |
| L3 | `ayas-edge` | SSR on wasm32-wasip1 | server, render-ssr |

`ayas-primitives` (L1) and `ayas-mcp` (L2) were added on 2026-12-27 with D-15 and D-17.
`ayas-native` (L2) was added on 2026-12-31 with D-24.

M0 = **9 seed crates + facade**: elements, reactive, core, macros, render-ssr, router,
style, server, cli, ayas. `ayas-scene/gpu`, `render-dom`, `cache`, `assets`, `build`,
`dev`, `platform`, and the adapters are born in milestones M1-M5 (PRD §12), each in the
PR that uses it.

### 4.2 Dependency rules

1. Dependencies point only **down** (L0 ← L1 ← L2 ← L3); never the reverse.
2. `ayas-core` depends on no macro, no OS, and no async runtime.
3. `ayas-macros` never depends on runtime crates (only `syn`/`quote`/`proc-macro2` +
   `ayas-elements`).
4. No L0/L1 crate has `axum`/`tokio` in its deps (async only in `ayas-server`/`build`/`dev`).
5. Mechanical check: `cargo xtask check-deps` reads `cargo metadata` and fails on
   forbidden edges (matrix in `xtask/src/deps.rs`).

### 4.3 The `rsx` surface (D-02)

```
rsx! {
    <main class="mx-auto max-w-3xl p-6">
        <h1 class="text-2xl font-semibold">"Ayas"</h1>
        <p class="text-sm text-muted">{move || format!("clicks: {}", count.get())}</p>
        <button class="btn" onclick={move |_| count.update(|n| *n += 1)}
                aria-label="Increment">"+"</button>
        <Show when={move || count.get() > 3}>
            <p role="status">"More than 3"</p>
        </Show>
    </main>
}
```

Parser rules (v1):

- HTML elements in lowercase (from the schema); components in PascalCase
  (`<Counter n=3 />`); fragments `<>…</>`.
- Attributes: `name="literal"`, `name={expr}`, booleans (`disabled`), spreads `{..attrs}`,
  `if` in a value (`class={if on { "is-on" } }`). `class` can repeat (concatenates).
- Hyphenated names (`aria-label`, `data-*`) accepted by the lexer; `aria-*`/`role` validated
  against the schema (an ARIA attribute not allowed on the role = error with a suggestion).
- Events: `onclick`, `oninput`, … (HTML API); the value is a `FnMut(Event)` closure.
- Children: elements, `"text"`, `{expr}` (accepts `impl Into<Node>`), `if`/`for` in `{…}`.
- Keying: `for` requires `key={…}` on element lists.
- `.rsx`: `ayas::rsx_file!("ui/card.rsx")` reads the file with the same parser (the
  `ayas dev` watcher must watch `*.rsx`). Docs default: inline `rsx!{}`
  (rustfmt, spans, rust-analyzer). `.rsx` is sugar, not a second language.
- Errors: `syn::Error` with the span on the token; `trybuild` snapshot tests.

### 4.4 The `Node` IR and the renderer contract

```rust
#[derive(Clone)]
pub struct Node(Rc<NodeData>);

pub enum NodeData {
    Element { tag: ElemId, attrs: Vec<Attr>, listeners: Vec<Listener>, children: Vec<Node>, key: Option<Key> },
    Text(Cow<'static, str>),
    Static(Node),                       // immutable subtree (built once)
    Dynamic(Rc<dyn Fn() -> Node>),      // reactive slot: evaluates and subscribes
    Fragment(Vec<Node>),
}
```

- `rsx!` produces a `Node`; **there is no** generic per-renderer trait in the public API.
- A renderer is a consumer: `Ssr` writes bytes; `Dom` creates/updates nodes; `Scene` builds
  the layout tree. Each receives the same IR.
- `Dynamic` is the only reactive point; the renderer keeps the affected `Node` and
  re-evaluates only that slot (dirty tracking per slot, not per tree).
- Conformance: `ayas-test-support` defines a common suite (element, attribute, text,
  conditional, keyed list, event) that all renderers must pass.

### 4.5 Hydration contract (C-03)

1. The macro assigns each `Dynamic`/boundary element a `SlotId: u64` =
   `blake3(file ‖ line ‖ col ‖ counter)` (same source compiled for server and wasm).
2. SSR emits `data-ay="<hex>"` on the element; dynamic text emits `<!--ay:<hex>-->`.
3. The client walks the DOM, maps `data-ay` to a slot, and attaches the closure; it does
   not re-render.
4. Mismatch (missing/extra/different-typed id): **dev** = error with a subtree diff;
   **prod** = re-render the subtree and log (no crash).
5. Payloads: JSON with escaping of `<`, `/`, U+2028/2029; never raw interpolated HTML.

### 4.6 Server facade (C-04)

```rust
// public API of ayas-server (axum stays private)
let app = Router::new()
    .page("/", pages::index)
    .route(Method::GET, "/api/todos", api::todos::list)
    .server_fns::<TodosApi>();

Server::new(app)
    .state(state)
    .timeout(Duration::from_secs(30))
    .body_limit(1 << 20)
    .compression([Encoding::Zstd, Encoding::Brotli])
    .serve("0.0.0.0:3000").await?;
```

- Public: `ayas::http::*` (`http` crate), `HeaderMap`, `StatusCode`, `Body`.
- Private: `axum::Router`, `tower::Layer`, `hyper` stay inside `ayas-server`; optional
  interop via the `axum-compat` feature (to use external `tower-http` layers).
- Runtime: `tokio` with minimal features, `worker_threads = min(cores, 8)`, `TCP_NODELAY`,
  HTTP/1.1 + HTTP/2 auto; graceful shutdown with a deadline; `tracing` + `Server-Timing`.

### 4.7 Style engine: pipeline and extension

```
sources (rs/rsx/css)
  → Scanner (per file, cached by hash) → class tokens
  → ClassIR (variants │ utility │ value │ modifier)
  → Resolver (theme, @theme, plugin utilities)
  → AST CSS (lightningcss) → minify → hash → style.<hash>.css
  → at SSR: set of used classes → per-route critical CSS
  → on native: ClassIR → StyleDesc (documented subset)
```

Extension:

```rust
pub trait StylePlugin: Send + Sync + 'static {
    fn name(&self) -> &'static str;
    fn theme(&self, theme: &mut Theme) {}
    fn utilities(&self, reg: &mut UtilityRegistry) {}
    fn variants(&self, reg: &mut VariantRegistry) {}
    fn native_map(&self, map: &mut NativeStyleMap) {}
}
```

- Registered in `ayas.toml` (`[[style.plugins]]`); CSS-first (`@utility`, `@custom-variant`)
  is the preferred plugin format.
- **Out of v1**: `@plugin` for legacy JS plugins (warning), `corePlugins`, `separator`.
- v1 compatibility matrix: tokens + spacing scale + colors (oklch) + typography
  + flex/grid + radius/shadow + variants (hover/focus-visible/active/disabled/dark/
  responsive/aria-*/data-*/group-*/peer-*) + arbitrary values.
- **Oracle**: in CI, for each fixture we compare our CSS with the Tailwind v4 CLI's
  (normalized). Without an oracle, "compatible" is an opinion.
- Determinism: ordering by layers (`theme`, `base`, `utilities`, `variants`), stable hash.

### 4.8 Cache (C-06)

```
~/.ayas/cache/
  index.db            SQLite (WAL): objects(hash BLOB PK, kind, size, created, last_used, refs)
                                     manifests(key BLOB PK, json, kind, created, last_used, refs)
  objects/ab/cdef…    blob zstd (BLAKE3, sharded por 1 byte)
  tmp/                atomic write (tmp + rename)
```

Manifest (the "semantic tree"):

```json
{ "v": 1, "kind": "css|wasm|asset|codegen|rustc-unit",
  "toolchain": "rustc 1.95.0 (…)", "target": "aarch64-unknown-linux-gnu",
  "inputs": {"src/a.rs": "blake3:…"}, "deps": ["blake3:…"],
  "outputs": ["blake3:…"] }
```

- Key = BLAKE3 of the canonical JSON (fixed field order).
- Materialization: hardlink → reflink (FICLONE) → copy; atomic write.
- GC: global quota (`ayas.toml`), LRU by `last_used`, `refs` of active projects
  protected; `ayas clean --cache`.
- Concurrency: per-key lock (flock); 2 processes building the same key = one waits.
- Rust deps: **sccache** (`SCCACHE_DIR=~/.ayas/cache/sccache`) in v1; an own `ayas-rustc`
  after the Cargo cache stabilizes (D-06).
- "dedupe across projects": the store is global → N projects with the same deps occupy
  the space of the union, not the sum (reported in `ayas doctor` as `dedupe ratio`).

### 4.9 Dev loop and HMR (C-07)

- `ayas dev` = **supervisor** that binds the listener and passes the descriptor to the
  server child (SCM_RIGHTS on Unix; duplicated handle on Windows); rebuild → new child
  → health-check → drain the old one (signal + deadline) → the old one exits.
- State: `#[ayas::hot_state]` / `HotState<T>` (dev only); serialized to
  `.ayas/dev/hotstate.bin` (postcard) on drain and restored at startup (opt-in).
- CSS: `<link>` swap over WS (no reload). Views: incremental wasm rebuild + module swap
  via `import(url#hash)`. Errors: HTML overlay + rustc JSON (clickable span).
- Watch: `notify` + 30-100 ms debounce; ignores `.ayas/`, `target/`, `.git/`; watches
  `.rsx`; route removal is handled without a full restart.

### 4.10 a11y pipeline (C-08/D-08)

1. `ayas-elements` generates, from WHATWG HTML + WAI-ARIA: the implicit role per element,
   the ARIA attributes allowed per role, global attributes, events.
2. `ayas-core::a11y` builds `A11yNode { id, role, name, value, state, children }` from
   `Node` + attributes (name = `aria-label` → text → `title` → placeholder).
3. DOM: real HTML (the browser does the rest). GPU: `accesskit` adapter (desktop/android/ios).
4. Gates: insta snapshot per component; `ayas lint a11y` in dev (interactive element
   without a name, invalid `role`, `aria-*` forbidden on the role); focus/keyboard test
   in the common suite.

### 4.11 Native renderer in two layers (C-08)

- `ayas-scene` (no GPU): resolved style → taffy → `LayoutResult` → display list
  (ops: rect/rrect/shadow/text/glyph/image/clip/layer) → diff → dirty rects. Headless
  tests with `insta` over the display list.
- `ayas-gpu`: wgpu 31: pipelines, glyph atlas, layer caching, frame pacing
  (vsync/present mode), recovery from device/surface loss.
- `trait Rasterizer`: `vello` (compute) → `vello_hybrid` (GLES) → `vello_cpu`.
- Text: `parley` (shaping) + own atlas; IME and a11y via `ayas-platform`.

### 4.12 Gates (C-09): see `docs/dev-charter.md`

`cargo xtask ci` = fmt + clippy `-D warnings` + nextest + doctests + trybuild + insta +
`check-deps` + `check-size` (≤600 lines) + `cargo-deny` + wasm build +
`a11y snapshots` + `docs -D warnings`. Benchmarks separate (`cargo xtask bench`).

---

## 5. Implementation plan addendum: M0

Goal: `ayas new hello && ayas dev` serves styled HTML (SSR), with `rsx!` and Tailwind-like
classes; `cargo xtask ci` green. 10 PRs, in order; each closes with the gate.

| PR | Title | Crates | Output |
|---|---|---|---|
| 1 | `chore: workspace bootstrap + xtask + ci` | root, xtask | workspace, toolchain, licenses, charter, `cargo xtask ci` |
| 2 | `feat(elements): html + aria schema generator` | ayas-elements | generated schema + tests; no dependencies |
| 3 | `feat(reactive): signals, scopes, memos` | ayas-reactive | tests; `Copy` handles; docs |
| 4 | `feat(core): Node IR, attrs, events, a11y node` | ayas-core | tests + a11y snapshots |
| 5 | `feat(macros): rsx! parser + schema errors` | ayas-macros | trybuild snapshots; spans |
| 6 | `feat(render-ssr): Html renderer + escaping` | ayas-render-ssr | insta snapshots; common suite |
| 7 | `feat(router): file routes + typed paths` | ayas-router | test with an `app/` fixture |
| 8 | `feat(style): theme + utility grammar v0` | ayas-style | golden vs Tailwind fixtures |
| 9 | `feat(server): axum facade + SSR dispatch` | ayas-server | `integration test (tower::ServiceExt)` |
| 10 | `feat(cli): ayas new / dev / build` | ayas-cli | `ayas new hello && ayas dev` OK |

File structure (root):

```
ayas/
├── Cargo.toml            [workspace] members = crates/*, examples/*, xtask
├── rust-toolchain.toml   stable + componentes (rustfmt, clippy)
├── rustfmt.toml  clippy.toml  deny.toml  .gitignore  .editorconfig
├── LICENSE-MIT  LICENSE-APACHE  README.md  CONTRIBUTING.md  SECURITY.md  CHANGELOG.md
├── crates/ayas-*/        src/lib.rs (≤600 lines) + tests/
├── xtask/                ci | check-deps | check-size | bench
├── examples/hello/
└── docs/                 PRD.md  architecture-review-01.md  decisions.md  dev-charter.md
```

Each PR's definition of "done": code + tests + API docs (`missing_docs = deny`) +
green `cargo xtask ci` + CHANGELOG if applicable. No exceptions.

---

## 6. Points for the owner (closed by D-18, except item 7)

1. `onclick` (HTML API) over `on:click`: closed, HTML names (D-18).
2. `.rsx` as optional sugar via `rsx_file!`: closed, sugar (D-02).
3. inline `style="..."` in v1: closed, allowed as escape hatch (D-18).
4. `ayas-reactive` as its own crate: closed, own crate (D-18, section 4.1).
5. i18n: closed, out of v1 (D-18).
6. Telemetry: closed, off by default and opt-in (D-18).
7. crates.io token: still an owner action; then `cargo login` and
   `tools/reserve-crates.sh` (publishes 0.0.1 placeholders for all 26 names).

---

## 7. Sources

- Dioxus `rsx!` docs: https://docs.rs/dioxus/latest/dioxus/prelude/macro.rsx.html
- Dioxus html attributes (extensions, define_elements): https://github.com/DioxusLabs/dioxus/blob/main/packages/html/README.md
- Tailwind v4 functions & directives: https://tailwindcss.com/docs/functions-and-directives
- Tailwind v4 custom styles (`@utility`, `@custom-variant`): https://tailwindcss.com/docs/adding-custom-styles
- W3C Core-AAM 1.2: https://www.w3.org/TR/core-aam-1.2/
- AccessKit architecture: https://github.com/AccessKit/accesskit/blob/main/ARCHITECTURE.md
- axum vs actix (2026): https://rustify.rs/articles/rust-axum-vs-actix-web-2026 ; https://sharpskill.dev/en/blog/rust/rust-actix-web-vs-axum-comparison
- Cargo cross-workspace cache goal: https://goals.rust-lang.org/2026/cargo-cross-workspace-cache.html
- sccache local cache: https://github.com/mozilla/sccache/blob/main/docs/Local.md
- kache (content-addressed rustc cache): https://ninja.kunobi.com/blog/what-kache-actually-caches
- Rust target-dir size (Rust blog 2026-08): cited in PRD Appendix B
