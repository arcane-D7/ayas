//! HEAD suppression across dispatch paths and middleware.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};

use ayas_core::Node;
use ayas_server::http::{Method, Request, StatusCode};
use ayas_server::{Body, Router, Server};

static MIDDLEWARE_COUNT: AtomicUsize = AtomicUsize::new(0);

fn run<F: Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(future)
}

fn request(method: Method, path: &str) -> Request<Body> {
    Request::builder()
        .method(method)
        .uri(path)
        .body(Body::empty())
        .expect("request")
}

#[test]
fn static_head_keeps_file_metadata_and_middleware_headers() {
    use std::sync::atomic::AtomicU64;
    static NEXT: AtomicU64 = AtomicU64::new(0);
    MIDDLEWARE_COUNT.store(0, Ordering::SeqCst);
    let root = std::env::temp_dir().join(format!(
        "ayas-head-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&root).expect("directory");
    let content = "body { color: red; }";
    std::fs::write(root.join("style.css"), content).expect("file");
    let server = Server::new(
        Router::new()
            .static_dir("/", &root)
            .middleware("/", |_ctx, next| {
                MIDDLEWARE_COUNT.fetch_add(1, Ordering::SeqCst);
                let mut response = next.run(_ctx)?;
                response
                    .headers_mut()
                    .insert("x-mw", "ran".parse().expect("header"));
                Ok(response)
            }),
    )
    .expect("server");
    let get = run(server.handle(request(Method::GET, "/style.css")));
    assert_eq!(get.headers().get("content-length"), None);
    let head = run(server.handle(request(Method::HEAD, "/style.css")));
    assert_eq!(head.status(), StatusCode::OK);
    assert_eq!(head.headers()["content-type"], "text/css; charset=utf-8");
    assert_eq!(head.headers()["content-length"], content.len().to_string());
    assert_eq!(head.headers()["x-mw"], "ran");
    assert!(
        run(head.into_body().into_string())
            .expect("body")
            .is_empty()
    );
    assert_eq!(MIDDLEWARE_COUNT.load(Ordering::SeqCst), 2);
    std::fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn head_404_runs_middleware_and_preserves_configured_page_headers() {
    let server = Server::new(
        Router::new()
            .not_found_page(|_| Ok(Node::text("missing")))
            .middleware("/", |_ctx, next| {
                let mut response = next.run(_ctx)?;
                response
                    .headers_mut()
                    .insert("x-mw", "ran".parse().expect("header"));
                Ok(response)
            }),
    )
    .expect("server");
    let head = run(server.handle(request(Method::HEAD, "/missing")));
    assert_eq!(head.status(), StatusCode::NOT_FOUND);
    assert_eq!(head.headers()["content-type"], "text/html; charset=utf-8");
    assert_eq!(head.headers()["x-mw"], "ran");
    assert!(
        run(head.into_body().into_string())
            .expect("body")
            .is_empty()
    );
    let get = run(server.handle(request(Method::GET, "/missing")));
    assert_eq!(
        run(get.into_body().into_string()).expect("body"),
        "<!DOCTYPE html>missing"
    );
}

#[test]
fn head_api_and_method_mismatch_are_empty() {
    let server = Server::new(
        Router::new()
            .route(Method::GET, "/api", |_| {
                let mut response = ayas_server::http::Response::new(Body::from("api-body"));
                response
                    .headers_mut()
                    .insert("content-type", "text/plain".parse().expect("header"));
                Ok(response)
            })
            .route(Method::HEAD, "/explicit-head", |_| {
                Ok(ayas_server::http::Response::new(Body::from("head-api")))
            }),
    )
    .expect("server");
    let head = run(server.handle(request(Method::HEAD, "/api")));
    assert_eq!(head.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert!(head.headers().contains_key("allow"));
    assert!(
        run(head.into_body().into_string())
            .expect("body")
            .is_empty()
    );
    let explicit = run(server.handle(request(Method::HEAD, "/explicit-head")));
    assert_eq!(explicit.status(), StatusCode::OK);
    assert_eq!(explicit.headers()["content-length"], "8");
    assert!(
        run(explicit.into_body().into_string())
            .expect("body")
            .is_empty()
    );
}
