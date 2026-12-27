//! OpenAPI schemas emitted by controller annotations.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use ayas::http::{Method, Request, StatusCode};
use ayas::prelude::*;
use ayas::{Body, Router, Server, json_response};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, schemars::JsonSchema)]
struct Todo {
    id: u32,
    title: String,
}
#[derive(Serialize, Deserialize, schemars::JsonSchema)]
struct NewTodo {
    title: String,
}
#[derive(Serialize, Deserialize, schemars::JsonSchema)]
struct Filter {
    done: Option<bool>,
    limit: Option<u32>,
}

struct Todos;

#[controller("/api/todos")]
impl Todos {
    #[post("/")]
    #[openapi(body = NewTodo, query = Filter, response = Todo, summary = "Create a todo")]
    fn create(_ctx: &RequestContext) -> Result<ayas::http::Response<Body>, ServerError> {
        json_response(&Todo {
            id: 1,
            title: "x".to_owned(),
        })
    }
}

#[test]
fn controller_schemas_build_and_serve_openapi_document() {
    let routes = __ayas_openapi_routes();
    assert_route_metadata(&routes);
    assert_schema_properties(&routes);
    assert_openapi_route_response(routes);
}

fn assert_route_metadata(routes: &[ayas::openapi::RouteDoc]) {
    assert_eq!(routes.len(), 1);
    assert_eq!(routes[0].path, "/api/todos");
    assert_eq!(routes[0].method, "POST");
    assert_eq!(routes[0].operation_id, "Todos.create");
    assert_eq!(routes[0].summary.as_deref(), Some("Create a todo"));
}

fn assert_schema_properties(routes: &[ayas::openapi::RouteDoc]) {
    let doc = ayas::openapi::document("Test API", "0.1.0", routes);
    let post = &doc["paths"]["/api/todos"]["post"];
    assert_eq!(post["operationId"], "Todos.create");
    assert!(
        post["requestBody"]["content"]["application/json"]["schema"]["properties"]["title"]
            .is_object()
    );
    assert!(
        post["responses"]["200"]["content"]["application/json"]["schema"]["properties"]["id"]
            .is_object()
    );
    let params = post["parameters"].as_array().expect("query params");
    assert!(
        params
            .iter()
            .any(|entry| entry["name"] == "done" && entry["in"] == "query")
    );
    assert!(
        params
            .iter()
            .any(|entry| entry["name"] == "limit" && entry["in"] == "query")
    );
}

fn assert_openapi_route_response(routes: Vec<ayas::openapi::RouteDoc>) {
    let router = Router::new().route(Method::GET, "/openapi.json", move |_ctx| {
        ayas::openapi::response("Test API", "0.1.0", &routes)
    });
    let server = Server::new(router).expect("server");
    let request = Request::builder()
        .method(Method::GET)
        .uri("/openapi.json")
        .body(Body::empty())
        .expect("request");
    let response = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime")
        .block_on(server.handle(request));
    assert_eq!(response.status(), StatusCode::OK);
    let body = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("runtime")
        .block_on(response.into_body().into_string())
        .expect("body");
    assert!(body.contains("\"openapi\":\"3.1.0\""));
    assert!(body.contains("/api/todos"));
}
