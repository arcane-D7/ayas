# ayas-build

Build orchestration for Ayas projects (M1):

- `generate_routes(root, app_dir)`: scans `app/` with `ayas-router` and renders the
  generated Rust module (modules via `#[path]`, nested layout wrapping, pages and
  not-found page).
- `write_routes(root, app_dir)`: writes `.ayas/gen/routes.rs`.

The generated file exposes `pub fn register(router: ayas::Router) -> ayas::Router` and is
included by the project entry (`mod generated { include!(...) }`).

Conventions (M1):

- `page.rs` exports `pub fn page(ctx: &ayas::RequestContext) -> ayas::Node`.
- `layout.rs` exports `pub fn layout(children: ayas::Node) -> ayas::Node`.
- `not_found.rs` exports `pub fn not_found(ctx: &ayas::RequestContext) -> ayas::Node`.

`route.rs` (API routes), `loading.rs`, `error.rs` and `middleware.rs` are M2; a
`route.rs` file fails generation with a clear error.
