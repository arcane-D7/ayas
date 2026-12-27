//! Middleware facade integration: prefix order and short-circuit responses.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::sync::{Arc, Mutex};

use ayas::http::{HeaderValue, Method, Request, StatusCode};
use ayas::prelude::*;
use ayas::{Body, Next, Router, Server, ServerError};

fn append(response: &mut ayas::http::Response<Body>, value: &'static str) {
    let headers = response.headers_mut();
    let order = headers
        .get("x-order")
        .and_then(|header| header.to_str().ok())
        .map_or_else(|| value.to_owned(), |old| format!("{old},{value}"));
    headers.insert("x-order", HeaderValue::from_str(&order).unwrap());
}

fn root_middleware(
    ctx: RequestContext,
    next: Next,
) -> Result<ayas::http::Response<Body>, ServerError> {
    let mut response = next.run(ctx)?;
    let existing = response
        .headers()
        .get("x-order")
        .and_then(|value| value.to_str().ok());
    let order = existing.map_or_else(|| "root".to_owned(), |value| format!("root,{value}"));
    response
        .headers_mut()
        .insert("x-order", HeaderValue::from_str(&order).unwrap());
    response
        .headers_mut()
        .insert("x-root", HeaderValue::from_static("1"));
    Ok(response)
}

fn admin_middleware(
    ctx: RequestContext,
    next: Next,
) -> Result<ayas::http::Response<Body>, ServerError> {
    if ctx.path() == "/admin" {
        return Err(ServerError::new(StatusCode::UNAUTHORIZED, "denied"));
    }
    let mut response = next.run(ctx)?;
    append(&mut response, "admin");
    response
        .headers_mut()
        .insert("x-admin", HeaderValue::from_static("1"));
    Ok(response)
}

fn request(server: &Server, path: &str) -> ayas::http::Response<Body> {
    let request = Request::builder()
        .method(Method::GET)
        .uri(path)
        .body(Body::empty())
        .unwrap();
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(server.handle(request))
}

#[test]
fn middleware_runs_in_prefix_order_and_can_short_circuit() {
    let router = Router::new()
        .page("/", |_| Ok(Node::element("p").child("home").build()))
        .page("/admin", |_| Ok(Node::element("p").child("admin").build()))
        .page("/admin/check", |_| {
            Ok(Node::element("p").child("check").build())
        })
        .middleware("/", root_middleware)
        .middleware("/admin", admin_middleware);
    let server = Server::new(router).unwrap();
    let denied = request(&server, "/admin");
    assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
    let denied_body = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(denied.into_body().into_string())
        .unwrap();
    assert_eq!(denied_body, "denied");
    let nested = request(&server, "/admin/check");
    assert_eq!(nested.status(), StatusCode::OK);
    assert_eq!(nested.headers()["x-order"], "root,admin");
    assert_eq!(nested.headers()["x-root"], "1");
    assert_eq!(nested.headers()["x-admin"], "1");
    let home = request(&server, "/");
    assert_eq!(home.status(), StatusCode::OK);
    assert_eq!(home.headers()["x-order"], "root");
    assert_eq!(home.headers()["x-root"], "1");
}

#[test]
fn middleware_prefix_validation_rejects_invalid_prefix() {
    let router = Router::new().middleware("api", |ctx, next| next.run(ctx));
    assert!(Server::new(router).is_err());
}

#[test]
fn middleware_context_retains_matched_route_parameters() {
    let seen = Arc::new(Mutex::new(String::new()));
    let capture = Arc::clone(&seen);
    let router = Router::new()
        .page("/users/[id]", |_| Ok(Node::element("p").build()))
        .middleware("/users", move |ctx, next| {
            *capture.lock().unwrap() = ctx.param("id").unwrap_or("").to_owned();
            next.run(ctx)
        });
    let server = Server::new(router).unwrap();
    let _response = request(&server, "/users/42");
    assert_eq!(*seen.lock().unwrap(), "42");
}
