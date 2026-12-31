//! Integration tests for development HMR script injection.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::future::Future;

use ayas_core::Node;
use ayas_macros::rsx;
use ayas_server::http::{Method, Request};
use ayas_server::{Body, Router, Server};

const URL: &str = "http://127.0.0.1:9";
const TAG: &str = "<script src=\"http://127.0.0.1:9/__ayas/hmr.js\"></script>";

fn block_on<F: Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(future)
}

fn body(server: &Server, method: Method, path: &str) -> (u16, String) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    let status = response.status().as_u16();
    let text = block_on(response.into_body().into_string()).expect("body");
    (status, text)
}

fn html_page() -> Node {
    rsx! { <html><body><main>"page body"</main></body></html> }
}

#[test]
fn injects_page_html_before_body_end() {
    let server = Server::with_hmr_url(
        Router::new().page("/", |_ctx| Ok(html_page())),
        Some(URL.into()),
    )
    .expect("server");
    let (status, html) = body(&server, Method::GET, "/");
    assert_eq!(status, 200);
    assert!(html.contains(&format!("</main>{TAG}</body>")), "{html}");
}

#[test]
fn injects_ppr_shell_chunk() {
    let server = Server::with_hmr_url(
        Router::new().page_ppr("/", |_ctx| Ok(html_page())),
        Some(URL.into()),
    )
    .expect("server");
    let (status, html) = body(&server, Method::GET, "/");
    assert_eq!(status, 200);
    assert!(html.contains(&format!("</main>{TAG}</body>")), "{html}");
}

#[test]
fn injects_custom_not_found_html() {
    let router = Router::new().not_found_page(|_ctx| Ok(html_page()));
    let server = Server::with_hmr_url(router, Some(URL.into())).expect("server");
    let (status, html) = body(&server, Method::GET, "/missing");
    assert_eq!(status, 404);
    assert!(html.contains(&format!("</main>{TAG}</body>")), "{html}");
}

#[test]
fn leaves_html_unchanged_without_hmr_url() {
    let server = Server::with_hmr_url(
        Router::new().page("/", |_ctx| Ok(Node::text("plain"))),
        None,
    )
    .expect("server");
    let (_, html) = body(&server, Method::GET, "/");
    assert_eq!(html, "<!DOCTYPE html>plain");
}

#[test]
fn does_not_inject_into_static_files() {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "ayas-hmr-static-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("static dir");
    std::fs::write(dir.join("asset.html"), "<html><body>static</body></html>").expect("asset");
    let server = Server::with_hmr_url(Router::new().static_dir("/", &dir), Some(URL.into()))
        .expect("server");
    let (_, html) = body(&server, Method::GET, "/asset.html");
    assert_eq!(html, "<html><body>static</body></html>");
    let _ = std::fs::remove_dir_all(dir);
}
