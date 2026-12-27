//! Integration tests: SSR dispatch, API routes, errors, tower `Service`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::future::Future;

use ayas_core::Node;
use ayas_macros::rsx;
use ayas_server::http::{Method, Request, Response, StatusCode};
use ayas_server::{Body, Router, Server, ServerError};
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
