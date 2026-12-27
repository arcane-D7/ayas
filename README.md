# Ayas

A Rust full-stack framework that renders one view tree on the web, on desktop and on mobile. Ayas serves HTML on the server, patches the DOM through WASM, and draws natively on the GPU, with routing, API routes, server functions and caching in the same project.

Status: M1 complete. `cargo xtask ci` is green (12 gates) and the blog template runs:
static pages, a hydrated island and server functions. Next milestone is M2 (API routes,
middleware, SSE/WS, Cache Components, primitives); see `sprint-planning/PLAN-M1.md`,
`sprint-planning/PLAN.md` and `docs/PRD.md` section 12.

## Quick start (M1)

```bash
cargo build -p ayas-cli
./target/debug/ayas new blog --template blog
cd blog
../target/debug/ayas dev    # or put target/debug on your PATH
```

Open http://127.0.0.1:3000: `/` and `/about` are static pages, `/posts/hello-ayas` is
server rendered with an island (hydrated from the wasm bundle) and two server functions.
`ayas build` also writes the static export to `.ayas/static` and the island bundle to
`.ayas/public`.

M1 ships: generated `app/` routing (layouts, not-found, server functions), `#[island]`
with scope-based wasm hydration, `#[server]` JSON endpoints with wasm fetch stubs and a
per-request memo cache, `public/` asset manifest and static serving, SSG export and the
hello/blog templates.

Prerequisites for islands: `rustup target add wasm32-unknown-unknown` and the
`wasm-bindgen` CLI 0.2.131 (`cargo install wasm-bindgen-cli --version 0.2.131 --locked`
or the prebuilt release). `ayas dev` compiles CSS from `theme.css` and the scanned class
attributes, builds the app and islands, serves `.ayas/public` and restarts on changes.

`ayas dev` compiles `theme.css` plus the classes found in `app/` and `src/` into
`.ayas/public/style.css`, builds the app and serves it on http://127.0.0.1:3000 (restarts
when files change). `ayas build` runs `cargo build` after regenerating CSS, assets and
islands, then runs the binary with `--ssg=.ayas/static`.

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
- [CONTRIBUTING.md](CONTRIBUTING.md): dev setup, gate command, commit rules.
- [SECURITY.md](SECURITY.md): private vulnerability reporting.
- [CHANGELOG.md](CHANGELOG.md): notable changes, Keep a Changelog format.

## Licence

MIT OR Apache-2.0.
