//! `#[server]` host side: generated JSON endpoints.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::future::Future;

use ayas::http::{Method, Request, StatusCode};
use ayas::prelude::*;
use ayas::{Body, Router, Server};

#[server]
fn double(n: u32) -> Result<u32, ServerError> {
    Ok(n * 2)
}

#[server]
fn fail(flag: bool) -> Result<String, ServerError> {
    if flag {
        Err(ServerError::bad_request("nope"))
    } else {
        Ok("fine".to_owned())
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime")
        .block_on(future)
}

fn post(server: &Server, path: &str, body: &str) -> ayas::http::Response<Body> {
    let request = Request::builder()
        .method(Method::POST)
        .uri(path)
        .body(Body::from_text(body))
        .expect("request");
    block_on(server.handle(request))
}

#[test]
fn server_fns_round_trip_json() {
    let router = Router::new()
        .route(Method::POST, "/__ayas/fn/double", |ctx| {
            __ayas_server_handler_double(ctx)
        })
        .route(Method::POST, "/__ayas/fn/fail", |ctx| {
            __ayas_server_handler_fail(ctx)
        });
    let server = Server::new(router).expect("server");

    let response = post(&server, "/__ayas/fn/double", r#"{"n":21}"#);
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/json")
    );
    assert_eq!(
        block_on(response.into_body().into_string()).expect("body"),
        "42"
    );

    let response = post(&server, "/__ayas/fn/fail", r#"{"flag":true}"#);
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = block_on(response.into_body().into_string()).expect("body");
    assert!(body.contains("\"error\":\"nope\""), "{body}");

    let response = post(&server, "/__ayas/fn/fail", r#"{"flag":false}"#);
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        block_on(response.into_body().into_string()).expect("body"),
        "\"fine\""
    );

    let response = post(&server, "/__ayas/fn/double", "not json");
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body = block_on(response.into_body().into_string()).expect("body");
    assert!(body.contains("invalid arguments"), "{body}");
}

#[test]
fn server_fn_wrapper_calls_the_function_directly() {
    assert_eq!(double(4).expect("ok"), 8);
    assert_eq!(fail(false).expect("ok"), "fine");
}
