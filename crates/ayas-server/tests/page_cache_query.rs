//! Query-aware page cache and path variant invalidation.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::time::Duration;

use ayas_cache::revalidate_path;
use ayas_core::Node;
use ayas_server::http::Request;
use ayas_server::{Body, Router, Server};

async fn get(server: &Server, path: &str) -> ayas_server::http::Response<Body> {
    server
        .handle(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
}

#[tokio::test]
async fn raw_query_variants_cache_independently_and_revalidate_together() {
    let path = "/query-cache-s41";
    revalidate_path(path);
    let server = Server::new(
        Router::new().page_cached(path, Duration::from_secs(60), |ctx| {
            Ok(Node::text(ctx.query().unwrap_or("plain").to_owned()))
        }),
    )
    .unwrap();
    let first = get(&server, "/query-cache-s41?a=1").await;
    assert_eq!(first.headers()["x-ayas-cache"], "MISS");
    assert_eq!(
        first.into_body().into_string().await.unwrap(),
        "<!DOCTYPE html>a=1"
    );
    let first_hit = get(&server, "/query-cache-s41?a=1").await;
    assert_eq!(first_hit.headers()["x-ayas-cache"], "HIT");
    assert_eq!(
        first_hit.into_body().into_string().await.unwrap(),
        "<!DOCTYPE html>a=1"
    );

    let second = get(&server, "/query-cache-s41?a=2").await;
    assert_eq!(second.headers()["x-ayas-cache"], "MISS");
    assert_eq!(
        second.into_body().into_string().await.unwrap(),
        "<!DOCTYPE html>a=2"
    );
    assert_eq!(
        get(&server, "/query-cache-s41?a=2").await.headers()["x-ayas-cache"],
        "HIT"
    );

    let plain = get(&server, path).await;
    assert_eq!(plain.headers()["x-ayas-cache"], "MISS");
    assert_eq!(get(&server, path).await.headers()["x-ayas-cache"], "HIT");
    revalidate_path(path);
    assert_eq!(
        get(&server, "/query-cache-s41?a=1").await.headers()["x-ayas-cache"],
        "MISS"
    );
    assert_eq!(
        get(&server, "/query-cache-s41?a=2").await.headers()["x-ayas-cache"],
        "MISS"
    );
    assert_eq!(get(&server, path).await.headers()["x-ayas-cache"], "MISS");
    revalidate_path(path);
}
