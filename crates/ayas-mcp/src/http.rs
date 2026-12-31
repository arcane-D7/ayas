//! Local HTTP transport for the read-only MCP JSON-RPC endpoint.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use axum::body::{Body, to_bytes};
use axum::extract::State;
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use serde_json::{Value, json};

use crate::{audit, provider::AgentProvider, token};

struct McpState {
    provider: Arc<dyn AgentProvider>,
    root: PathBuf,
}

/// Returns the ten supported read-only tools and their JSON object schemas.
pub fn tools() -> Vec<Value> {
    [
        ("get_errors", "Return current compiler errors.", json!({})),
        ("get_compilation_issues", "Return compiler errors and warnings.", json!({})),
        ("compile_route", "Check whether a route is known.", json!({"route":{"type":"string"}})),
        ("get_routes", "List application routes.", json!({})),
        ("get_logs", "Return recent development logs.", json!({})),
        ("get_project_metadata", "Return project and development metadata.", json!({})),
        ("get_component_catalog", "List available accessible primitives.", json!({})),
        ("get_design_tokens", "Read design tokens from the project theme.", json!({})),
        ("get_cache_state", "Return build cache usage.", json!({})),
        ("get_request_insights", "Return recent dev-only request metadata (method, path, status, duration, and time); no headers or bodies are collected.", json!({})),
    ].into_iter().map(|(name, description, properties)| json!({"name":name,"description":description,"inputSchema":{"type":"object","properties":properties,"additionalProperties":false}})).collect()
}

/// Builds the authenticated MCP router mounted at `/__ayas/mcp`.
pub fn router(provider: Arc<dyn AgentProvider>, root: PathBuf) -> axum::Router {
    let state = Arc::new(McpState { provider, root });
    axum::Router::new()
        .route("/__ayas/mcp", post(handle))
        .with_state(state)
}

async fn handle(State(state): State<Arc<McpState>>, request: Request<Body>) -> Response {
    if !valid_host(request.headers()) {
        drain(request).await;
        return plain(StatusCode::FORBIDDEN, "forbidden host");
    }
    if !valid_origin(request.headers()) {
        drain(request).await;
        return plain(StatusCode::FORBIDDEN, "forbidden origin");
    }
    if !authorized(request.headers(), &state.root) {
        drain(request).await;
        return (
            StatusCode::UNAUTHORIZED,
            [(header::WWW_AUTHENTICATE, "Bearer")],
            "unauthorized",
        )
            .into_response();
    }
    let body = match to_bytes(request.into_body(), 1_048_576).await {
        Ok(body) => body,
        Err(_) => return plain(StatusCode::PAYLOAD_TOO_LARGE, "request body too large"),
    };
    let value: Value = match serde_json::from_slice(&body) {
        Ok(value) => value,
        Err(_) => return rpc_error(Value::Null, -32700, "parse error"),
    };
    if !value.is_object() {
        return rpc_error(Value::Null, -32600, "invalid request");
    }
    if value
        .get("method")
        .and_then(Value::as_str)
        .is_some_and(|method| method.starts_with("notifications/"))
        || value.get("id").is_none()
    {
        return StatusCode::ACCEPTED.into_response();
    }
    json_response(process(value, &state))
}

/// Consumes a rejected request body so closing the connection preserves the response.
async fn drain(request: Request<Body>) {
    let _ = to_bytes(request.into_body(), 1_048_576).await;
}

fn process(request: Value, state: &McpState) -> Value {
    let id = request.get("id").cloned().unwrap_or(Value::Null);
    if request.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return rpc_error_value(id, -32600, "invalid request");
    }
    let Some(method) = request.get("method").and_then(Value::as_str) else {
        return rpc_error_value(id, -32600, "invalid request");
    };
    let params = &request["params"];
    let result = match method {
        "initialize" => {
            json!({"protocolVersion":params.get("protocolVersion").cloned().unwrap_or(json!("2025-03-26")),"capabilities":{"tools":{}},"serverInfo":{"name":"ayas-dev","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools":tools()}),
        "tools/call" => return call_tool(id, params, state),
        _ => return rpc_error_value(id, -32601, "method not found"),
    };
    json!({"jsonrpc":"2.0","id":id,"result":result})
}

fn call_tool(id: Value, params: &Value, state: &McpState) -> Value {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let started = Instant::now();
    let result = if tools().iter().any(|tool| tool["name"] == name) {
        state.provider.call(name, &args)
    } else {
        Err(format!("unknown tool `{name}`"))
    };
    let duration = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let status = if result.is_ok() { "ok" } else { "error" };
    if let Err(err) = audit::append(&state.root, name, &args, status, duration) {
        eprintln!("warning: failed to append MCP audit record: {err}");
    }
    let (text, is_error) = match result {
        Ok(value) => (
            serde_json::to_string(&value).unwrap_or_else(|_| "null".into()),
            false,
        ),
        Err(message) => (message, true),
    };
    json!({"jsonrpc":"2.0","id":id,"result":{"content":[{"type":"text","text":text}],"isError":is_error}})
}

fn authorized(headers: &HeaderMap, root: &std::path::Path) -> bool {
    let Ok(Some(token)) = token::read_token(root) else {
        return false;
    };
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        == Some(format!("Bearer {token}").as_str())
}

fn valid_host(headers: &HeaderMap) -> bool {
    headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .and_then(host_name)
        .is_some_and(|host| matches!(host, "localhost" | "127.0.0.1" | "::1"))
}

fn host_name(host: &str) -> Option<&str> {
    if host == "::1" {
        return Some(host);
    }
    if let Some(rest) = host.strip_prefix('[') {
        let (ip, suffix) = rest.split_once(']')?;
        if ip != "::1" || !valid_port_suffix(suffix) {
            return None;
        }
        return Some(ip);
    }
    let (name, suffix) = match host.split_once(':') {
        Some((name, port)) => (name, Some(port)),
        None => (host, None),
    };
    if name.contains(':')
        || suffix.is_some_and(|port| port.is_empty() || !port.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    Some(name)
}

fn valid_port_suffix(suffix: &str) -> bool {
    suffix.is_empty()
        || suffix
            .strip_prefix(':')
            .is_some_and(|port| !port.is_empty() && port.bytes().all(|byte| byte.is_ascii_digit()))
}

fn valid_origin(headers: &HeaderMap) -> bool {
    let Some(origin) = headers.get(header::ORIGIN) else {
        return true;
    };
    let Ok(origin) = origin.to_str() else {
        return false;
    };
    let Some(authority) = origin.strip_prefix("http://") else {
        return false;
    };
    matches!(
        host_name(authority),
        Some("localhost" | "127.0.0.1" | "::1")
    ) && !authority.contains('/')
}

fn rpc_error(id: Value, code: i32, message: &str) -> Response {
    json_response(rpc_error_value(id, code, message))
}
fn rpc_error_value(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}})
}
fn json_response(value: Value) -> Response {
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        value.to_string(),
    )
        .into_response()
}
fn plain(status: StatusCode, text: &'static str) -> Response {
    (status, text).into_response()
}
