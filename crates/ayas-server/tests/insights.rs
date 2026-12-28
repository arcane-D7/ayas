//! Request-insights ring integration coverage.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::future::Future;

use ayas_core::Node;
use ayas_server::http::Request;
use ayas_server::{Body, Router, Server};
use serde_json::Value;

fn block_on<F: Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(future)
}

fn request(server: &Server, path: &str) -> (u16, String) {
    let request = Request::builder()
        .uri(path)
        .body(Body::empty())
        .expect("request");
    let response = block_on(server.handle(request));
    let status = response.status().as_u16();
    let body = block_on(response.into_body().into_string()).expect("body");
    (status, body)
}

fn server(enabled: bool) -> Server {
    Server::new(Router::new().page("/", |_| Ok(Node::element("h1").child("home").build())))
        .expect("server")
        .with_request_insights(enabled)
}

fn assert_entry(entry: &Value, path: &str, status: u16) {
    assert_eq!(entry["method"], "GET");
    assert_eq!(entry["path"], path);
    assert_eq!(entry["status"], status);
    assert!(entry["duration_ms"].is_number());
    assert!(entry["time_ms"].is_number());
}

#[test]
fn enabled_server_records_route_and_missing_path_without_query() {
    let server = server(true);
    assert_eq!(request(&server, "/?secret=query").0, 200);
    assert_eq!(request(&server, "/missing?x=1").0, 404);
    let (_, body) = request(&server, "/__ayas/insights");
    let snapshot: Value = serde_json::from_str(&body).expect("insights json");
    assert_eq!(snapshot["capacity"], 200);
    assert_eq!(snapshot["count"], 2);
    let entries = snapshot["entries"].as_array().expect("entries");
    assert_entry(&entries[0], "/", 200);
    assert_entry(&entries[1], "/missing", 404);
}

#[test]
fn internal_requests_are_excluded_and_disabled_endpoint_is_404() {
    let disabled = server(false);
    assert_eq!(request(&disabled, "/__ayas/insights").0, 404);
    assert_eq!(request(&disabled, "/").0, 200);

    let enabled = server(true);
    assert_eq!(request(&enabled, "/__ayas/fn/x").0, 404);
    let (_, body) = request(&enabled, "/__ayas/insights");
    let snapshot: Value = serde_json::from_str(&body).expect("insights json");
    assert_eq!(snapshot["count"], 0);
}

#[test]
fn custom_capacity_drops_oldest_entries() {
    let server = Server::new(Router::new())
        .expect("server")
        .with_request_insights_capacity(2);
    for path in ["/first", "/second", "/third"] {
        assert_eq!(request(&server, path).0, 404);
    }
    let (_, body) = request(&server, "/__ayas/insights");
    let snapshot: Value = serde_json::from_str(&body).expect("insights json");
    assert_eq!(snapshot["capacity"], 2);
    assert_eq!(snapshot["count"], 2);
    assert_eq!(snapshot["entries"][0]["path"], "/second");
    assert_eq!(snapshot["entries"][1]["path"], "/third");
}
