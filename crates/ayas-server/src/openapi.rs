//! OpenAPI 3.1 document generation from route descriptions.

use serde_json::{Map, Value, json};

use crate::{Body, ServerError, json_response};

/// Documentation metadata for one HTTP route.
#[derive(Debug, Clone, Default)]
pub struct RouteDoc {
    /// HTTP method, such as `GET` or `POST`.
    pub method: String,
    /// Route path, such as `/api/items`.
    pub path: String,
    /// Stable operation identifier.
    pub operation_id: String,
    /// Optional human-readable operation summary.
    pub summary: Option<String>,
    /// Optional JSON schema for query parameters.
    pub query_schema: Option<Value>,
    /// Optional JSON schema for the request body.
    pub body_schema: Option<Value>,
    /// Optional JSON schema for the successful response.
    pub response_schema: Option<Value>,
}

/// Builds a deterministic OpenAPI 3.1 document for the supplied routes.
pub fn document(title: &str, version: &str, routes: &[RouteDoc]) -> Value {
    let mut sorted = routes.iter().collect::<Vec<_>>();
    sorted.sort_by(|left, right| (&left.path, &left.method).cmp(&(&right.path, &right.method)));
    let mut paths = Map::new();
    for route in sorted {
        let operation = operation(route);
        let methods = paths
            .entry(route.path.clone())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(methods) = methods {
            methods.insert(route.method.to_lowercase(), operation);
        }
    }
    json!({"openapi":"3.1.0", "info":{"title":title,"version":version}, "paths":paths})
}

fn operation(route: &RouteDoc) -> Value {
    let mut result = Map::new();
    result.insert("operationId".to_owned(), json!(route.operation_id));
    if let Some(summary) = &route.summary {
        result.insert("summary".to_owned(), json!(summary));
    }
    if let Some(schema) = &route.query_schema {
        result.insert("parameters".to_owned(), query_parameters(schema));
    }
    if let Some(schema) = &route.body_schema {
        result.insert(
            "requestBody".to_owned(),
            json!({
                "required": true,
                "content": {"application/json": {"schema": schema}}
            }),
        );
    }
    result.insert("responses".to_owned(), json!({
        "200": {
            "description": "OK",
            "content": {"application/json": {"schema": route.response_schema.as_ref().unwrap_or(&json!({}))}}
        }
    }));
    Value::Object(result)
}

fn query_parameters(schema: &Value) -> Value {
    let Some(properties) = schema.get("properties").and_then(Value::as_object) else {
        return json!([{"name":"query", "in":"query", "schema":schema}]);
    };
    let required = schema.get("required").and_then(Value::as_array);
    Value::Array(
        properties
            .iter()
            .map(|(name, property)| {
                let mut parameter = Map::from_iter([
                    ("name".to_owned(), json!(name)),
                    ("in".to_owned(), json!("query")),
                    ("schema".to_owned(), property.clone()),
                ]);
                if let Some(required) = required {
                    parameter.insert(
                        "required".to_owned(),
                        json!(required.iter().any(|entry| entry.as_str() == Some(name))),
                    );
                }
                Value::Object(parameter)
            })
            .collect(),
    )
}

/// Encodes an OpenAPI document as an `application/json` response.
pub fn response(
    title: &str,
    version: &str,
    routes: &[RouteDoc],
) -> Result<http::Response<Body>, ServerError> {
    json_response(&document(title, version, routes))
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;
    use http::header::CONTENT_TYPE;

    #[test]
    fn documents_query_body_response_and_required_fields() {
        let route = RouteDoc {
            method: "POST".to_owned(),
            path: "/todos".to_owned(),
            operation_id: "Todos.create".to_owned(),
            summary: Some("Create a todo".to_owned()),
            query_schema: Some(
                json!({"properties":{"limit":{"type":"integer"}},"required":["limit"]}),
            ),
            body_schema: Some(json!({"type":"object"})),
            response_schema: Some(json!({"type":"object"})),
        };
        let doc = document("Test", "1", &[route]);
        let post = &doc["paths"]["/todos"]["post"];
        assert_eq!(doc["openapi"], "3.1.0");
        assert_eq!(post["parameters"][0]["required"], true);
        assert_eq!(
            post["requestBody"]["content"]["application/json"]["schema"]["type"],
            "object"
        );
        assert_eq!(
            post["responses"]["200"]["content"]["application/json"]["schema"]["type"],
            "object"
        );
    }

    #[test]
    fn documents_minimal_route_and_json_response() {
        let route = RouteDoc {
            method: "GET".to_owned(),
            path: "/health".to_owned(),
            operation_id: "Health.check".to_owned(),
            ..RouteDoc::default()
        };
        let doc = document("Test", "1", std::slice::from_ref(&route));
        assert_eq!(
            doc["paths"]["/health"]["get"]["operationId"],
            "Health.check"
        );
        assert!(doc["paths"]["/health"]["get"]["summary"].is_null());
        let response = response("Test", "1", &[route]).expect("json response");
        assert_eq!(response.headers()[CONTENT_TYPE], "application/json");
    }
}
