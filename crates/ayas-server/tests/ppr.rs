//! PPR route mode integration tests.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use ayas_core::Node;
use ayas_server::http::{Method, Request, StatusCode};
use ayas_server::{Body, Router, Server, ServerError};

fn ppr_node() -> Node {
    Node::fragment(vec![
        Node::suspense(Node::text("load a"), || Node::text("A")),
        Node::suspense(Node::text("load b"), || Node::text("B")),
    ])
}

async fn response(router: Router, method: Method) -> ayas_server::http::Response<Body> {
    let server = Server::new(router).expect("server");
    let request = Request::builder()
        .method(method)
        .uri("/ppr")
        .body(Body::empty())
        .expect("request");
    server.handle(request).await
}

#[tokio::test]
async fn streams_shell_then_ordered_hole_swaps() {
    let router = Router::new().page_ppr("/ppr", |_ctx| Ok(ppr_node()));
    let response = response(router, Method::GET).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()["content-type"],
        "text/html; charset=utf-8"
    );
    assert_eq!(response.headers()["x-ayas-ppr"], "stream");
    let output = ayas_render_ssr::render_document_stream(&ppr_node());
    let expected = format!(
        "{}{}{}",
        output.shell,
        ayas_render_ssr::hole_swap_chunk(0, "A"),
        ayas_render_ssr::hole_swap_chunk(1, "B")
    );
    assert_eq!(
        response.into_body().into_string().await.expect("body"),
        expected
    );
}

#[tokio::test]
async fn head_and_method_allow_are_page_compatible() {
    let router = || Router::new().page_ppr("/ppr", |_ctx| Ok(ppr_node()));
    let head = response(router(), Method::HEAD).await;
    assert_eq!(head.status(), StatusCode::OK);
    assert!(
        head.into_body()
            .into_string()
            .await
            .expect("head body")
            .is_empty()
    );
    let post = response(router(), Method::POST).await;
    assert_eq!(post.status(), StatusCode::METHOD_NOT_ALLOWED);
    let allow = post.headers()["allow"].to_str().expect("allow");
    assert!(allow.contains("GET") && allow.contains("HEAD"));
}

#[tokio::test]
async fn middleware_wraps_ppr_and_handler_errors_map_to_500() {
    let router = Router::new()
        .page_ppr("/ppr", |_ctx| Ok(ppr_node()))
        .middleware("/ppr", |ctx, next| {
            let mut response = next.run(ctx)?;
            response
                .headers_mut()
                .insert("x-wrapped", "yes".parse().expect("header"));
            Ok(response)
        });
    let wrapped = response(router, Method::GET).await;
    assert_eq!(wrapped.headers()["x-wrapped"], "yes");
    let failed = response(
        Router::new().page_ppr("/ppr", |_ctx| Err(ServerError::internal("failed"))),
        Method::GET,
    )
    .await;
    assert_eq!(failed.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!failed.headers().contains_key("x-ayas-ppr"));
    let body = failed.into_body().into_string().await.expect("error body");
    assert!(body.is_empty() || !body.contains("swap"));
}
