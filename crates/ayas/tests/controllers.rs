//! Controller attribute integration: generated routes execute through the server.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use ayas::http::{Method, Request, StatusCode};
use ayas::prelude::*;
use ayas::{Body, Router, Server, json_response, json_with_status};

struct Todos;

#[controller("/api/todos")]
impl Todos {
    #[get("/")]
    fn list(_ctx: &RequestContext) -> Result<ayas::http::Response<Body>, ServerError> {
        json_response(&vec!["a", "b"])
    }

    #[post("/")]
    fn create(ctx: &RequestContext) -> Result<ayas::http::Response<Body>, ServerError> {
        let body = ctx.body_str().unwrap_or("");
        json_with_status(StatusCode::CREATED, &serde_json::json!({ "body": body }))
    }

    #[get("/[id]")]
    fn one(ctx: &RequestContext) -> Result<ayas::http::Response<Body>, ServerError> {
        json_response(&serde_json::json!({ "id": ctx.param("id").unwrap_or("") }))
    }
}

fn request(server: &Server, method: Method, path: &str, body: &str) -> ayas::http::Response<Body> {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .body(Body::from_text(body))
        .unwrap();
    tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(server.handle(request))
}

#[test]
fn controller_registers_get_post_and_dynamic_routes() {
    let router = __ayas_controller_register(Router::new());
    let server = Server::new(router).unwrap();
    let list = request(&server, Method::GET, "/api/todos", "");
    assert_eq!(list.status(), StatusCode::OK);
    let list_body = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(list.into_body().into_string())
        .unwrap();
    assert!(list_body.contains("a"), "{list_body}");

    let created = request(&server, Method::POST, "/api/todos", "payload");
    assert_eq!(created.status(), StatusCode::CREATED);
    let created_body = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(created.into_body().into_string())
        .unwrap();
    assert!(created_body.contains("payload"), "{created_body}");

    let one = request(&server, Method::GET, "/api/todos/7", "");
    assert_eq!(one.status(), StatusCode::OK);
    let one_body = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap()
        .block_on(one.into_body().into_string())
        .unwrap();
    assert!(one_body.contains("\"id\":\"7\""), "{one_body}");
}
