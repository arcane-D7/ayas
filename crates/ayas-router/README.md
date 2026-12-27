# ayas-router

File-based routing for Ayas: scan the `app/` directory, match request paths and build
URLs from typed params.

## Route files

Only these names carry routing meaning inside `app_dir` (default `app`):

- `page.rs` (page route), `route.rs` (API route)
- `layout.rs`, `loading.rs`, `error.rs`, `not_found.rs`, `middleware.rs`
- any other `.rs` file is an ordinary module and is ignored by the scanner

Folders starting with `_` are private and skipped. Route groups `(name)` do not add a
URL segment but carry their `layout.rs`. Dynamic folders are `[name]` and catch-all
folders are `[...name]`.

Precedence at match time: static > dynamic > catch-all, segment by segment. Routes
whose URL shape collides (for example `[id]` and `[slug]` in the same folder, or a
route group that duplicates a path) are a scan error naming both files.

## Example

```rust
use ayas_router::build_routes;

let table = build_routes(&[
    "layout.rs".to_owned(),
    "page.rs".to_owned(),
    "blog/[slug]/page.rs".to_owned(),
    "docs/[...path]/page.rs".to_owned(),
]).expect("valid fixture");

let hit = table.match_path("/blog/hello%20world").expect("dynamic route");
assert_eq!(hit.param("slug"), Some("hello world"));

let url = table
    .route("/blog/[slug]")
    .expect("route exists")
    .url(&[("slug", "hello world")])
    .expect("url");
assert_eq!(url, "/blog/hello%20world");
```

## Limits (M0)

- `.rsx` route entries are not scanned yet; entries are `.rs` files.
- Path matching is byte-wise; NFC normalization and platform case folding are not
  applied. Percent-encoding is decoded for params (lossy for invalid escapes).
- The router never touches the filesystem while matching; path traversal stays a
  concern of the static file server, not of route matching.
