//! Line-delimited JSON-RPC MCP server for local agent clients.

use std::io::{self, BufRead, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

use serde_json::{Value, json};

const FORWARDED: [&str; 10] = [
    "get_errors",
    "get_compilation_issues",
    "compile_route",
    "get_routes",
    "get_logs",
    "get_project_metadata",
    "get_component_catalog",
    "get_design_tokens",
    "get_cache_state",
    "get_request_insights",
];

/// Reads JSON-RPC requests from stdin and writes one response line per request.
pub fn run(cwd: &Path) -> io::Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut output = stdout.lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if let Some(response) = handle_line(cwd, &line) {
            writeln!(output, "{response}")?;
            output.flush()?;
        }
    }
    Ok(())
}

/// Processes one JSON-RPC line, returning no response for notifications.
pub fn handle_line(cwd: &Path, line: &str) -> Option<String> {
    let request: Value = match serde_json::from_str(line) {
        Ok(value) => value,
        Err(_) => return Some(error(Value::Null, -32700, "parse error")),
    };
    let id = request.get("id").cloned().unwrap_or(Value::Null);
    let method = request.get("method").and_then(Value::as_str).unwrap_or("");
    if method.starts_with("notifications/") || request.get("id").is_none() {
        return None;
    }
    let result = match method {
        "initialize" => {
            json!({"protocolVersion":request.pointer("/params/protocolVersion").cloned().unwrap_or(json!("2025-03-26")),"capabilities":{"tools":{}},"serverInfo":{"name":"ayas-mcp","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools":local_tools()}),
        "tools/call" => return Some(envelope(id, call_local(cwd, &request["params"]))),
        _ => return Some(error(id, -32601, "method not found")),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}).to_string())
}

fn local_tools() -> Vec<Value> {
    vec![
        tool(
            "ayas_index",
            "Inspect the current Ayas dev server and available tools.",
            json!({}),
        ),
        tool(
            "ayas_call",
            "Call one read-only tool on the running Ayas dev server.",
            json!({"tool":{"type":"string"},"arguments":{"type":"object"}}),
        ),
        tool(
            "ayas_docs",
            "Read bundled Ayas documentation.",
            json!({"topic":{"type":"string"}}),
        ),
    ]
}

fn tool(name: &str, description: &str, properties: Value) -> Value {
    json!({"name":name,"description":description,"inputSchema":{"type":"object","properties":properties,"additionalProperties":false}})
}

fn call_local(cwd: &Path, params: &Value) -> Value {
    let name = params.get("name").and_then(Value::as_str).unwrap_or("");
    let args = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let outcome = match name {
        "ayas_index" => index(cwd),
        "ayas_call" => forward(cwd, &args),
        "ayas_docs" => docs(&args),
        _ => Err(format!("unknown tool `{name}`")),
    };
    let (text, is_error) = match outcome {
        Ok(text) => (text, false),
        Err(text) => (text, true),
    };
    json!({"content":[{"type":"text","text":text}],"isError":is_error})
}

fn index(cwd: &Path) -> Result<String, String> {
    let lock = read_lock(cwd);
    let token = crate::token::read_token(cwd)
        .ok()
        .flatten()
        .filter(|value| !value.is_empty());
    let port = lock
        .as_ref()
        .and_then(|value| value["mcp_port"].as_u64())
        .and_then(|value| u16::try_from(value).ok());
    let dev_running = port.is_some_and(|port| {
        TcpStream::connect_timeout(
            &SocketAddr::from(([127, 0, 0, 1], port)),
            Duration::from_millis(200),
        )
        .is_ok()
    });
    let lock_value = lock.map(|value| json!({"host":value["host"],"port":value["port"],"hmr_port":value["hmr_port"],"mcp_port":value["mcp_port"],"pid":value["pid"]})).unwrap_or(Value::Null);
    let tools: Vec<&str> = FORWARDED
        .iter()
        .copied()
        .chain(["ayas_index", "ayas_call", "ayas_docs"])
        .collect();
    Ok(json!({"dev_running":dev_running,"lock":lock_value,"tools":tools,"token_present":token.is_some()}).to_string())
}

fn forward(cwd: &Path, args: &Value) -> Result<String, String> {
    let name = args
        .get("tool")
        .and_then(Value::as_str)
        .ok_or("tool must be a string")?;
    let arguments = args.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let lock = read_lock(cwd).ok_or("dev server is not running; start `ayas dev` first")?;
    let port = lock["mcp_port"]
        .as_u64()
        .and_then(|value| u16::try_from(value).ok())
        .ok_or("dev server is not running; start `ayas dev` first")?;
    let token = crate::token::read_token(cwd)
        .map_err(|_| "dev server is not running; start `ayas dev` first")?
        .filter(|value| !value.is_empty())
        .ok_or("dev server is not running; start `ayas dev` first")?;
    let body = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":arguments}}).to_string();
    let (status, _, response) =
        crate::client::post_json(port, &format!("127.0.0.1:{port}"), Some(&token), &body)?;
    if status != 200 {
        return Err(format!("dev MCP returned HTTP {status}: {response}"));
    }
    let value: Value = serde_json::from_str(&response).map_err(|err| err.to_string())?;
    if let Some(error) = value.get("error") {
        return Err(error["message"]
            .as_str()
            .unwrap_or("dev MCP error")
            .to_owned());
    }
    let result = value.get("result").cloned().unwrap_or(Value::Null);
    if result.get("isError").and_then(Value::as_bool) == Some(true) {
        return Err(result
            .pointer("/content/0/text")
            .and_then(Value::as_str)
            .unwrap_or("tool call failed")
            .to_owned());
    }
    Ok(result.to_string())
}

fn docs(args: &Value) -> Result<String, String> {
    match args.get("topic").and_then(Value::as_str) {
        Some(name) => crate::docs::topic(name).map(str::to_owned).ok_or_else(|| {
            format!(
                "unknown docs topic `{name}`; valid topics: {}",
                crate::docs::topics()
                    .iter()
                    .map(|(name, _)| *name)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }),
        None => Ok(crate::docs::index()),
    }
}

fn read_lock(cwd: &Path) -> Option<Value> {
    std::fs::read(cwd.join(".ayas/dev/lock"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
}

fn envelope(id: Value, result: Value) -> String {
    json!({"jsonrpc":"2.0","id":id,"result":result}).to_string()
}
fn error(id: Value, code: i32, message: &str) -> String {
    json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}}).to_string()
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::cognitive_complexity)]
    fn handles_initialize_tools_index_forward_error_docs_and_unknown_method() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let root = std::env::temp_dir().join(format!(
            "ayas-stdio-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let init: Value = serde_json::from_str(
            &handle_line(
                &root,
                r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
            )
            .expect("init"),
        )
        .expect("json");
        assert_eq!(init["result"]["serverInfo"]["name"], "ayas-mcp");
        let list: Value = serde_json::from_str(
            &handle_line(&root, r#"{"id":2,"method":"tools/list"}"#).expect("list"),
        )
        .expect("json");
        assert_eq!(list["result"]["tools"].as_array().expect("tools").len(), 3);
        let index = handle_line(
            &root,
            r#"{"id":3,"method":"tools/call","params":{"name":"ayas_index"}}"#,
        )
        .expect("index");
        assert!(index.contains("dev_running"));
        assert!(index.contains("false"));
        let missing = handle_line(
            &root,
            r#"{"id":4,"method":"tools/call","params":{"name":"ayas_call"}}"#,
        )
        .expect("call");
        assert!(missing.contains("isError"));
        assert!(missing.contains("true"));
        assert!(handle_line(&root, r#"{"id":5,"method":"tools/call","params":{"name":"ayas_docs","arguments":{"topic":"overview"}}}"#).expect("docs").contains("Ayas overview"));
        assert!(
            handle_line(&root, r#"{"id":6,"method":"other"}"#)
                .expect("unknown")
                .contains("-32601")
        );
        assert!(handle_line(&root, "{").expect("parse").contains("-32700"));
        assert!(handle_line(&root, r#"{"method":"notifications/initialized"}"#).is_none());
        let _ = std::fs::remove_dir_all(root);
    }
}
