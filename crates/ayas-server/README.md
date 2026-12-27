# ayas-server

HTTP server facade for Ayas: route registration, SSR page dispatch, API routes and a
minimal `Server` builder. axum, tokio and tower stay inside the crate; the public API
uses the `http` crate vocabulary re-exported as `ayas_server::http`.

## Example

```rust
use ayas_core::Node;
use ayas_server::http::{Method,StatusCode};
use ayas_server::{Body,Router,Server,ServerError};

# async fn example() -> Result<(), ServerError> {
let router = Router::new()
    .page("/", |_ctx| Ok(Node::element("h1").child("Ayas").build()))
    .page("/blog/[slug]", |ctx| {
        let slug = ctx.param("slug").unwrap_or("?");
        Ok(Node::element("p").child(slug.to_owned()).build())
    })
    .route(Method::POST, "/api/echo", |_ctx| {
        Ok(http_response(StatusCode::CREATED, "ok"))
    });
let server = Server::new(router)?.timeout(std::time::Duration::from_secs(30)).body_limit(1 << 20);
server.serve("127.0.0.1:3000").await?;
# Ok(())
# }
# use ayas_server::http::Response;
# fn http_response(status: StatusCode, text: &str) -> Response<Body> {
#     let mut response = Response::new(Body::from(text));
#     *response.status_mut() = status;
#     response
# }
```

## Behaviour

- `Router::page_cached(pattern, ttl, handler)` caches rendered HTML by path. Responses include
  `x-ayas-cache: MISS` after rendering and `x-ayas-cache: HIT` when served from cache.
  `ayas_cache::revalidate_path(path)` invalidates the page entry; the Ayas facade also
  re-exports `revalidate_path` and `revalidate_tag`.
- Pages declaring `pub const REVALIDATE: u64 = N;` are generated as cached routes unless
  they also declare `STATIC`, which takes precedence.
- Page routes answer GET (and HEAD without a body) with `render_document` output and
  `content-type: text/html; charset=utf-8`.
- API routes answer the registered method and return the handler response as is.
- Dynamic `[name]` and catch-all `[...name]` patterns are matched with the
  `ayas-router` precedence (static > dynamic > catch-all).
- A path that matches a route with another method returns 405 with an `Allow` header.
- Unknown paths run the optional `not_found_page` with status 404, else a plain
  `Not Found` response.
- Handler errors become plain-text responses with their status code.
- `Router::middleware(prefix, handler)` wraps matching pages, API routes, static files and
  missing-route responses. Prefixes run in onion order from shortest to longest; `Next`
  continues the pipeline and middleware errors become plain-text responses.

## Limits (M0)

- Handlers are synchronous (`Fn(&RequestContext)`); async handlers, extractors,
  request bodies, SSE/WS, compression and server functions land in M1.
- `timeout` and `body_limit` are stored and applied where the synchronous dispatch
  allows; streaming bodies and async handlers will enforce the timeout fully.

- `Router::ws(pattern, handler)` registers a GET-only WebSocket route. It upgrades RFC 6455 requests and runs the async handler; a plain GET returns 400. WebSocket routes bypass the synchronous middleware chain.
- `sse_channel(capacity)` creates a bounded non-blocking sender and stream. `Sse::into_response()` sets `text/event-stream` and `no-cache`; the body ends after all senders are dropped.
- `WsSocket` exposes text/binary send, receive and close methods without exposing axum types. SSE and WebSocket types are re-exported by the `ayas` SSR facade.

## Public surface

- `Router::{new, page, route, ws, not_found_page}`
- `Server::{new, timeout, body_limit, serve, handle}`; implements
  `tower::Service<http::Request<Body>>`
- `RequestContext::{method, path, params, param, query, header, headers}`
- `Body::{empty, from_text, into_string}`, `ServerError`
- `Json<T>`, `Query<T>`, `Path<T>` decode request data; `json_response` and
  `json_with_status` encode JSON responses
- `openapi::{RouteDoc, document, response}` builds deterministic OpenAPI 3.1 JSON documents
  and serves them as `application/json`.
- `http` re-exports: `Method`, `StatusCode`, `HeaderMap`, `HeaderName`, `HeaderValue`,
  `Uri`, `Version`, `Request`, `Response`.
