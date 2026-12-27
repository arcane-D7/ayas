//! Integration coverage for cached page responses.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ayas_cache::revalidate_path;
use ayas_core::Node;
use ayas_server::http::Request;
use ayas_server::{Body, Router, Server};

static PAGE_COUNT: AtomicUsize = AtomicUsize::new(0);
static TTL_COUNT: AtomicUsize = AtomicUsize::new(0);

async fn get(server: &Server, path: &str) -> ayas_server::http::Response<Body> {
    server
        .handle(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
}

#[tokio::test]
async fn cached_page_reports_hit_and_revalidates_by_path() {
    PAGE_COUNT.store(0, Ordering::SeqCst);
    revalidate_path("/cached-s23");
    let server =
        Server::new(
            Router::new().page_cached("/cached-s23", Duration::from_secs(60), |_ctx| {
                let count = PAGE_COUNT.fetch_add(1, Ordering::SeqCst) + 1;
                Ok(Node::text(format!("render {count}")))
            }),
        )
        .unwrap();
    let first = get(&server, "/cached-s23").await;
    assert_eq!(first.headers()["x-ayas-cache"], "MISS");
    let body = first.into_body().into_string().await.unwrap();
    let second = get(&server, "/cached-s23").await;
    assert_eq!(second.headers()["x-ayas-cache"], "HIT");
    assert_eq!(second.into_body().into_string().await.unwrap(), body);
    assert_eq!(PAGE_COUNT.load(Ordering::SeqCst), 1);
    revalidate_path("/cached-s23");
    assert_eq!(
        get(&server, "/cached-s23").await.headers()["x-ayas-cache"],
        "MISS"
    );
    assert_eq!(PAGE_COUNT.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn cached_page_expires_after_ttl() {
    TTL_COUNT.store(0, Ordering::SeqCst);
    revalidate_path("/cached-ttl-s23");
    let server = Server::new(Router::new().page_cached(
        "/cached-ttl-s23",
        Duration::from_millis(40),
        |_ctx| {
            TTL_COUNT.fetch_add(1, Ordering::SeqCst);
            Ok(Node::text("ttl"))
        },
    ))
    .unwrap();
    assert_eq!(
        get(&server, "/cached-ttl-s23").await.headers()["x-ayas-cache"],
        "MISS"
    );
    tokio::time::sleep(Duration::from_millis(70)).await;
    assert_eq!(
        get(&server, "/cached-ttl-s23").await.headers()["x-ayas-cache"],
        "MISS"
    );
    assert_eq!(TTL_COUNT.load(Ordering::SeqCst), 2);
}
