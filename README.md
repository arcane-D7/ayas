# Ayas

A Rust full-stack framework that renders one view tree on the web, on desktop and on mobile. Ayas serves HTML on the server, patches the DOM through WASM, and draws natively on the GPU, with routing, API routes, server functions and caching in the same project.

Status: M2 complete. `cargo xtask ci` is green (12 gates) and the todo template runs:
controller CRUD with cache headers, SSE, OpenAPI and a hydrated wasm island. Next
milestone is M3 (streaming/PPR, HMR + error overlay, optimizations); see
`sprint-planning/PLAN-M2.md`, `sprint-planning/PLAN.md` and `docs/PRD.md` section 12.

## Quick start (M2)

```bash
cargo build -p ayas-cli
./target/debug/ayas new todo --template todo
cd todo
../target/debug/ayas dev    # or put target/debug on your PATH
```

Open http://127.0.0.1:3000: the static shell loads the `todo_board` island, which talks
to `/api/todos` (GET/POST, GET/PATCH/DELETE `/api/todos/[id]`), streams changes on
`/api/todos/events` (SSE) and publishes `/openapi.json`. The list endpoint is cached
through `ayas-cache` with `x-ayas-cache: HIT|MISS` and tag revalidation on mutations.

M2 ships: `app/**/route.rs` API routes and `Json`/`Query`/`Path` extractors,
`#[controller]` + `#[openapi]` controllers, `Router::middleware` + `app/**/middleware.rs`
onion middleware, SSE channels and `Router::ws` WebSocket helper, `ayas-cache` with
`#[cache]`, `revalidate_tag`/`revalidate_path`, ISR page caching (`REVALIDATE` +
`page_cached`, `x-ayas-cache`), OpenAPI 3.1 documents with `schemars`, `ayas-primitives`
v0 (Dialog, Menu, Tabs, Tooltip, Disclosure) with a11y-tree snapshots, and the hello,
blog and todo templates.

M1 features remain: generated `app/` routing (layouts, not-found, server functions),
`#[island]` with scope-based wasm hydration, `#[server]` JSON endpoints with wasm fetch
stubs and per-request memoization, `public/` asset manifest and static serving, SSG
export.

Limits carried out of M2 (see `sprint-planning/PLAN-M2.md`): handlers stay synchronous;
PPR (static shell + streamed holes) needs `<Suspense>` and is deferred to M3, while ISR
and tag revalidation are delivered; WebSocket routes bypass middleware; primitives
expose `handle_key` methods while DOM keyboard event payloads arrive with a later event
API; the tower middleware adapter for external layers is deferred.

Prerequisites for islands: `rustup target add wasm32-unknown-unknown` and the
`wasm-bindgen` CLI 0.2.131 (`cargo install wasm-bindgen-cli --version 0.2.131 --locked`
or the prebuilt release). `ayas dev` compiles CSS from `theme.css` and the scanned class
attributes, builds the app and islands, serves `.ayas/public` and restarts on changes.
`ayas build` compiles CSS, assets and islands, runs `cargo build`, then runs the binary
with `--ssg=.ayas/static`.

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
- [CONTRIBUTING.md](CONTRIBUTING.md): dev setup, gate command, commit rules.
- [SECURITY.md](SECURITY.md): private vulnerability reporting.
- [CHANGELOG.md](CHANGELOG.md): notable changes, Keep a Changelog format.

## Licence

MIT OR Apache-2.0.
