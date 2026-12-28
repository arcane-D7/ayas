//! Async PPR integration tests.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::time::Duration;

use ayas_core::Node;
use ayas_server::http::{Method, Request, StatusCode};
use ayas_server::ppr::PprPage;
use ayas_server::{Body, Router, Server, ServerError};

fn shell() -> Node {
    Node::fragment(vec![
        Node::suspense(Node::text("wait-a"), || Node::text("unused-a")),
        Node::suspense(Node::text("wait-b"), || Node::text("unused-b")),
    ])
}

async fn call(router: Router, method: Method) -> ayas_server::http::Response<Body> {
    Server::new(router)
        .expect("server")
        .handle(
            Request::builder()
                .method(method)
                .uri("/async")
                .body(Body::empty())
                .expect("request"),
        )
        .await
}

#[tokio::test]
async fn page_builder_uses_default_timeout_and_accepts_boxed_holes() {
    use ayas_server::ppr::{AsyncHole, DEFAULT_PPR_HOLE_TIMEOUT};
    assert_eq!(DEFAULT_PPR_HOLE_TIMEOUT, Duration::from_secs(10));
    let response = call(
        Router::new().page_ppr_async("/async", |_| {
            Ok(
                PprPage::new(Node::suspense(Node::text("wait"), || Node::text("unused")))
                    .hole_boxed(AsyncHole::new(async { Ok("ready".to_owned()) })),
            )
        }),
        Method::GET,
    )
    .await;
    assert!(
        response
            .into_body()
            .into_string()
            .await
            .expect("body")
            .contains("ready")
    );
}

#[tokio::test]
async fn shell_is_first_and_fast_hole_precedes_slow_hole() {
    let router = Router::new().page_ppr_async("/async", move |_| {
        Ok(PprPage::new(shell())
            .hole(async {
                tokio::time::sleep(Duration::from_millis(100)).await;
                Ok("slow".to_owned())
            })
            .hole(async { Ok("fast".to_owned()) }))
    });
    let response = call(router, Method::GET).await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = response
        .into_body()
        .into_string()
        .await
        .expect("stream body");
    assert!(body.starts_with("<!DOCTYPE html>"));
    assert!(body.contains("wait-a") && body.contains("wait-b"));
    assert!(!body.contains("unused-a"));
    assert!(body.find("fast").expect("fast chunk") < body.find("slow").expect("slow chunk"));
}

#[tokio::test]
async fn error_timeout_mismatch_and_handler_failure_have_contract_responses() {
    let failed = call(
        Router::new().page_ppr_async("/async", |_| {
            Ok(PprPage::new(shell())
                .hole(async { Err("<bad&>".to_owned()) })
                .hole(async { Ok("ok".to_owned()) }))
        }),
        Method::GET,
    )
    .await;
    let body = failed
        .into_body()
        .into_string()
        .await
        .expect("error stream");
    assert!(body.contains("data-ayas-hole-error=\"0\"") && body.contains("&lt;bad&amp;&gt;"));

    let timed = call(
        Router::new().page_ppr_async("/async", |_| {
            Ok(PprPage::new(Node::suspense(Node::text("wait"), || {
                Node::text("not used")
            }))
            .hole(async {
                tokio::time::sleep(Duration::from_millis(200)).await;
                Ok("late".to_owned())
            })
            .timeout(Duration::from_millis(30)))
        }),
        Method::GET,
    )
    .await
    .into_body()
    .into_string()
    .await
    .expect("timeout stream");
    assert!(timed.contains("timed out"));

    let mismatch = call(
        Router::new().page_ppr_async("/async", |_| Ok(PprPage::new(shell()))),
        Method::GET,
    )
    .await;
    assert_eq!(mismatch.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!mismatch.headers().contains_key("x-ayas-ppr"));
    let handler_error = call(
        Router::new().page_ppr_async("/async", |_| Err(ServerError::internal("failed"))),
        Method::GET,
    )
    .await;
    assert_eq!(handler_error.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!handler_error.headers().contains_key("x-ayas-ppr"));
}

#[tokio::test]
async fn head_post_and_middleware_match_page_route_contract() {
    let router = || {
        Router::new()
            .page_ppr_async("/async", |_| {
                Ok(PprPage::new(shell())
                    .hole(async { Ok("a".to_owned()) })
                    .hole(async { Ok("b".to_owned()) }))
            })
            .middleware("/async", |ctx, next| {
                let mut response = next.run(ctx)?;
                response
                    .headers_mut()
                    .insert("x-wrapped", "yes".parse().expect("header"));
                Ok(response)
            })
    };
    let head = call(router(), Method::HEAD).await;
    assert_eq!(head.status(), StatusCode::OK);
    assert_eq!(head.headers()["x-ayas-ppr"], "stream");
    assert!(
        head.into_body()
            .into_string()
            .await
            .expect("head body")
            .is_empty()
    );
    assert_eq!(
        call(router(), Method::GET).await.headers()["x-wrapped"],
        "yes"
    );
    let post = call(router(), Method::POST).await;
    assert_eq!(post.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert!(
        post.headers()["allow"]
            .to_str()
            .expect("allow")
            .contains("GET")
    );
}
