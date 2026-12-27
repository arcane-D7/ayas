# Ayas

A Rust full-stack framework that renders one view tree on the web, on desktop and on mobile. Ayas serves HTML on the server, patches the DOM through WASM, and draws natively on the GPU, with routing, API routes, server functions and caching in the same project.

Status: M0 in progress. The workspace builds and gates with `cargo xtask ci`; the 10-PR plan is in `docs/architecture-review-01.md` section 5 and the sprint tracking is in `sprint-planning/PLAN.md`.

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
- [CONTRIBUTING.md](CONTRIBUTING.md): dev setup, gate command, commit rules.
- [SECURITY.md](SECURITY.md): private vulnerability reporting.
- [CHANGELOG.md](CHANGELOG.md): notable changes, Keep a Changelog format.

## Licence

MIT OR Apache-2.0.
