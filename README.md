# Ayas

**Ayas** (Sanskrit *ayas*, "iron/metal" — a nod to Rust) is a full-stack,
multi-target UI framework written in Rust: one component tree for the web
(SSR, streaming, SSG, hydrated islands), native desktop and mobile (GPU
rendering, no WebView), and the server behind it.

> Status: **design phase** — PRD v0.1 + Architecture Review #1. No code yet.

## Documents

- [docs/PRD.md](docs/PRD.md) — product requirements, architecture, budgets, roadmap.
- [docs/architecture-review-01.md](docs/architecture-review-01.md) — review after the owner's
  decisions, refined architecture (v1.1) and the M0 implementation plan.
- [docs/decisions.md](docs/decisions.md) — decision log (D-01 … D-14).
- [docs/dev-charter.md](docs/dev-charter.md) — development rules (600-line files, dependency
  law, tests, gates).

## Shape (short)

- One `rsx!` tree (JSX-like, HTML API mirror, ARIA first-class) rendered by three renderers:
  HTML stream (SSR), wasm DOM patch/hydration, and a bespoke GPU renderer (wgpu + taffy +
  parley + accesskit).
- `ayas-server`: axum behind a façade — file-based routes, `#[server]` functions, API routes,
  controllers, SSE/WS, caching with tags.
- `ayas-style`: own Tailwind-v4-compatible CSS engine (CSS-first directives + plugin trait).
- `ayas-cache`: content-addressed, cross-project build cache (BLAKE3 + SQLite index).
- Accessibility from the MVP (schema-driven, `accesskit` on native).

## Licence

Dual-licensed under [MIT](LICENSE-MIT) OR [Apache-2.0](LICENSE-APACHE).
