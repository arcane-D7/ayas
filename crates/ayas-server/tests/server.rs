//! Integration tests: SSR dispatch, API routes, errors, tower `Service`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::future::Future;

use ayas_core::Node;
use ayas_macros::rsx;
use ayas_server::http::{Method, Request, Response, StatusCode};
use ayas_server::{Body, Json, Path, Query, Router, Server, ServerError, json_with_status};
use serde::{Deserialize, Serialize};
use tower::ServiceExt;

fn block_on<F: Future>(future: F) -> F::Output {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    runtime.block_on(future)
}

fn text_response(status: StatusCode, text: &str) -> Response<Body> {
    let mut response = Response::new(Body::from(text));
    *response.status_mut() = status;
    response
}

fn router() -> Router {
    Router::new()
        .page("/", |_ctx| {
            Ok(rsx! {
                <main class="p-6">
                    <h1>"Ayas"</h1>
                </main>
            })
        })
        .page("/blog/[slug]", |ctx| {
            let slug = ctx.param("slug").unwrap_or("missing");
            Ok(Node::element("p").child(format!("post: {slug}")).build())
        })
        .page("/boom", |_ctx| Err(ServerError::bad_request("bad input")))
        .route(Method::GET, "/api/health", |_ctx| {
            Ok(text_response(StatusCode::OK, "ok"))
        })
        .route(Method::POST, "/api/echo", |ctx| {
            let echo = ctx.query().unwrap_or("none");
            Ok(text_response(StatusCode::CREATED, &format!("echo:{echo}")))
        })
}

#[derive(Debug, Deserialize)]
struct ItemParams {
    id: String,
}

#[derive(Debug, Deserialize)]
struct ItemFilter {
    limit: u32,
}

#[derive(Debug, Deserialize)]
struct ItemInput {
    name: String,
}

#[derive(Debug, Serialize)]
struct ItemOutput {
    id: String,
    limit: u32,
    name: String,
}

fn extractor_router() -> Router {
    Router::new().route(Method::POST, "/api/items/[id]", |ctx| {
        let Path(path) = Path::<ItemParams>::from_request(ctx)?;
        let Query(query) = Query::<ItemFilter>::from_request(ctx)?;
        let Json(input) = Json::<ItemInput>::from_request(ctx)?;
        let output = ItemOutput {
            id: path.id,
            limit: query.limit,
            name: input.name,
        };
        json_with_status(StatusCode::CREATED, &output)
    })
}

#[test]
fn json_response_uses_ok_status_and_json_content_type() {
    let response = ayas_server::json_response(&ItemOutput {
        id: "x".to_owned(),
        limit: 1,
        name: "item".to_owned(),
    })
    .expect("json response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/json")
    );
}

#[test]
fn typed_extractors_return_created_json() {
    let server = Server::new(extractor_router()).expect("server");
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/items/abc?limit=4")
        .body(Body::from_text(r#"{"name":"widget"}"#))
        .expect("request");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::CREATED);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok()),
        Some("application/json")
    );
    assert_eq!(
        block_on(response.into_body().into_string()).expect("body"),
        r#"{"id":"abc","limit":4,"name":"widget"}"#
    );
}

#[test]
fn malformed_json_returns_bad_request() {
    let server = Server::new(extractor_router()).expect("server");
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/items/abc?limit=4")
        .body(Body::from_text("{"))
        .expect("request");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(
        block_on(response.into_body().into_string())
            .expect("body")
            .contains("invalid JSON body")
    );
}

#[test]
fn missing_path_and_query_fields_return_bad_request() {
    let server = Server::new(extractor_router()).expect("server");
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/items/abc")
        .body(Body::from_text(r#"{"name":"widget"}"#))
        .expect("request");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert!(
        block_on(response.into_body().into_string())
            .expect("body")
            .contains("invalid query string")
    );

    let missing_path = Router::new().route(Method::POST, "/api/items", |ctx| {
        let Path(path) = Path::<ItemParams>::from_request(ctx)?;
        Ok(text_response(StatusCode::OK, &path.id))
    });
    let server = Server::new(missing_path).expect("server");
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/items")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[test]
fn serves_ssr_page_through_tower_service() {
    let server = Server::new(router()).expect("server");
    let request = Request::builder()
        .uri("/")
        .body(Body::empty())
        .expect("request");
    let response = block_on(ServiceExt::oneshot(server, request)).expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("text/html; charset=utf-8")
    );
    let body = block_on(response.into_body().into_string()).expect("body");
    assert_eq!(
        body,
        "<!DOCTYPE html><main class=\"p-6\"><h1>Ayas</h1></main>"
    );
}

#[test]
fn dispatches_dynamic_params() {
    let server = Server::new(router()).expect("server");
    let request = Request::builder()
        .uri("/blog/hello%20world")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::OK);
    let body = block_on(response.into_body().into_string()).expect("body");
    assert_eq!(body, "<!DOCTYPE html><p>post: hello world</p>");
}

#[test]
fn head_requests_have_headers_and_no_body() {
    let server = Server::new(router()).expect("server");
    let request = Request::builder()
        .method(Method::HEAD)
        .uri("/")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::OK);
    let body = block_on(response.into_body().into_string()).expect("body");
    assert!(body.is_empty());
}

#[test]
fn unknown_path_returns_plain_404() {
    let server = Server::new(router()).expect("server");
    let request = Request::builder()
        .uri("/nope")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body = block_on(response.into_body().into_string()).expect("body");
    assert_eq!(body, "Not Found");
}

#[test]
fn custom_not_found_page_is_used() {
    let router = router().not_found_page(|ctx| {
        Ok(Node::element("p")
            .child(format!("missing {}", ctx.path()))
            .build())
    });
    let server = Server::new(router).expect("server");
    let request = Request::builder()
        .uri("/missing")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("text/html; charset=utf-8")
    );
    let body = block_on(response.into_body().into_string()).expect("body");
    assert_eq!(body, "<!DOCTYPE html><p>missing /missing</p>");
}

#[test]
fn wrong_method_returns_405_with_allow_header() {
    let server = Server::new(router()).expect("server");
    let request = Request::builder()
        .method(Method::POST)
        .uri("/")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    let allow = response
        .headers()
        .get("allow")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    assert!(allow.contains("GET"), "{allow}");
    assert!(allow.contains("HEAD"), "{allow}");
    let body = block_on(response.into_body().into_string()).expect("body");
    assert_eq!(body, "Method Not Allowed");
}

#[test]
fn api_routes_dispatch_by_method_and_query() {
    let server = Server::new(router()).expect("server");
    let post = Request::builder()
        .method(Method::POST)
        .uri("/api/echo?hi")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(post));
    assert_eq!(response.status(), StatusCode::CREATED);
    let body = block_on(response.into_body().into_string()).expect("body");
    assert_eq!(body, "echo:hi");

    let get = Request::builder()
        .uri("/api/echo")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(get));
    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    let health = Request::builder()
        .uri("/api/health")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(health));
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        block_on(response.into_body().into_string()).expect("body"),
        "ok"
    );
}

#[test]
fn handler_errors_become_text_responses() {
    let server = Server::new(router()).expect("server");
    let request = Request::builder()
        .uri("/boom")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        block_on(response.into_body().into_string()).expect("body"),
        "bad input"
    );
}

#[test]
fn static_patterns_win_over_dynamic_ones() {
    let router = Router::new()
        .page("/posts/[id]", |ctx| {
            Ok(Node::text(format!(
                "dynamic {}",
                ctx.param("id").unwrap_or("")
            )))
        })
        .page("/posts/new", |_ctx| Ok(Node::text("static")));
    let server = Server::new(router).expect("server");
    let request = Request::builder()
        .uri("/posts/new")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    let body = block_on(response.into_body().into_string()).expect("body");
    assert_eq!(body, "<!DOCTYPE html>static");
}

#[test]
fn invalid_route_patterns_fail_server_construction() {
    let router = Router::new().page("no-leading-slash", |_ctx| Ok(Node::text("x")));
    let error = Server::new(router).expect_err("invalid pattern");
    assert!(format!("{error}").contains("invalid route pattern"));
}

#[test]
fn timeout_and_body_limit_options_are_chainable() {
    let server = Server::new(router())
        .expect("server")
        .timeout(std::time::Duration::from_secs(5))
        .body_limit(1024);
    let request = Request::builder()
        .uri("/api/health")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::OK);
}

#[test]
fn request_context_exposes_headers_and_path() {
    let router = Router::new().page("/info", |ctx| {
        let custom = ctx.header("x-test").unwrap_or("none");
        Ok(Node::text(format!(
            "{} {} {}",
            ctx.method(),
            ctx.path(),
            custom
        )))
    });
    let server = Server::new(router).expect("server");
    let request = Request::builder()
        .uri("/info")
        .header("x-test", "value")
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    let body = block_on(response.into_body().into_string()).expect("body");
    assert_eq!(body, "<!DOCTYPE html>GET /info value");
}

fn temp_static_dir(tag: &str) -> std::path::PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "ayas-server-static-{tag}-{}-{nanos}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(dir.join("assets")).expect("assets dir");
    dir
}

#[test]
fn static_dir_serves_files_with_headers() {
    let dir = temp_static_dir("serve");
    std::fs::write(dir.join("style.css"), "body { color: red; }").expect("css");
    let server = Server::new(
        Router::new()
            .page("/", |_ctx| Ok(Node::text("home")))
            .static_dir("/", &dir),
    )
    .expect("server");
    let css = Request::builder()
        .uri("/style.css")
        .body(Body::empty())
        .expect("req");
    let response = block_on(server.handle(css));
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok()),
        Some("text/css; charset=utf-8")
    );
    assert_eq!(
        response
            .headers()
            .get("cache-control")
            .and_then(|v| v.to_str().ok()),
        Some("no-cache")
    );
    let home = Request::builder()
        .uri("/")
        .body(Body::empty())
        .expect("req");
    let response = block_on(server.handle(home));
    assert_eq!(
        block_on(response.into_body().into_string()).expect("body"),
        "<!DOCTYPE html>home"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn static_dir_hashed_assets_are_immutable() {
    let dir = temp_static_dir("hashed");
    std::fs::write(dir.join("assets/logo.abc123.png"), "png-bytes").expect("png");
    let server = Server::new(Router::new().static_dir("/", &dir)).expect("server");
    let png = Request::builder()
        .uri("/assets/logo.abc123.png")
        .body(Body::empty())
        .expect("req");
    let response = block_on(server.handle(png));
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok()),
        Some("image/png")
    );
    assert_eq!(
        response
            .headers()
            .get("cache-control")
            .and_then(|v| v.to_str().ok()),
        Some("public, max-age=31536000, immutable")
    );
    assert_eq!(
        block_on(response.into_body().into_string()).expect("body"),
        "png-bytes"
    );
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn static_dir_rejects_traversal_and_missing_files() {
    let dir = temp_static_dir("guard");
    std::fs::write(dir.join("ok.txt"), "ok").expect("txt");
    let server = Server::new(Router::new().static_dir("/", &dir)).expect("server");
    for uri in ["/missing.txt", "/%2e%2e/secret", "/../secret"] {
        let request = Request::builder()
            .uri(uri)
            .body(Body::empty())
            .expect("req");
        let response = block_on(server.handle(request));
        assert_eq!(response.status(), StatusCode::NOT_FOUND, "{uri}");
    }
    let request = Request::builder()
        .uri("/ok.txt")
        .body(Body::empty())
        .expect("req");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::OK);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn invalid_static_prefix_fails_server_construction() {
    let error = Server::new(Router::new().static_dir("assets", "/tmp")).expect_err("prefix");
    assert!(format!("{error}").contains("invalid static prefix"));
}

#[test]
fn request_context_reads_the_body_and_memoizes() {
    let router = Router::new()
        .route(Method::POST, "/api/echo", |ctx| {
            let body = ctx.body_str().unwrap_or("<invalid>");
            Ok(text_response(StatusCode::OK, &format!("echo:{body}")))
        })
        .page("/counted", |ctx| {
            let first: u32 = ctx.memoize("n", || 41);
            let second: u32 = ctx.memoize("n", || 99);
            Ok(Node::text(format!("{first} {second}")))
        });
    let server = Server::new(router).expect("server");
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/echo")
        .body(Body::from_text("hello body"))
        .expect("req");
    let response = block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        block_on(response.into_body().into_string()).expect("body"),
        "echo:hello body"
    );
    let request = Request::builder()
        .uri("/counted")
        .body(Body::empty())
        .expect("req");
    let response = block_on(server.handle(request));
    assert_eq!(
        block_on(response.into_body().into_string()).expect("body"),
        "<!DOCTYPE html>41 41"
    );
}
