//! End-to-end checks for the authenticated dev MCP endpoint.

use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

/// Validates the running MCP endpoint, token permissions, routes, audit and auth guards.
pub fn verify_mcp(project: &Path, _addr: SocketAddr) -> Result<String, String> {
    let lock: serde_json::Value = serde_json::from_slice(
        &fs::read(project.join(".ayas/dev/lock")).map_err(|err| err.to_string())?,
    )
    .map_err(|err| err.to_string())?;
    let port = lock["mcp_port"]
        .as_u64()
        .or_else(|| lock["hmr_port"].as_u64())
        .ok_or("lock has no MCP port")? as u16;
    let token =
        fs::read_to_string(project.join(".ayas/agent/token")).map_err(|err| err.to_string())?;
    if token.trim().len() < 32 {
        return Err("MCP token is too short".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(project.join(".ayas/agent/token"))
            .map_err(|err| err.to_string())?
            .permissions()
            .mode()
            & 0o777;
        if mode != 0o600 {
            return Err(format!("MCP token mode is {mode:o}, expected 600"));
        }
    }
    let endpoint = format!("127.0.0.1:{port}")
        .parse::<SocketAddr>()
        .map_err(|err| err.to_string())?;
    let init = post(
        endpoint,
        &token,
        None,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
    )?;
    if init.0 != 200 || !init.1.contains("ayas-dev") {
        return Err(format!("initialize failed: {} {}", init.0, init.1));
    }
    let listing = post(
        endpoint,
        &token,
        None,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
    )?;
    if listing.0 != 200 || !listing.1.contains("get_errors") || !listing.1.contains("get_routes") {
        return Err("tools/list omitted expected tools".into());
    }
    let routes = post(
        endpoint,
        &token,
        None,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_routes","arguments":{}}}"#,
    )?;
    if routes.0 != 200 || !routes.1.contains("/") {
        return Err("get_routes response omitted root route".into());
    }
    let insights = post(
        endpoint,
        token.trim(),
        None,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_request_insights","arguments":{}}}"#,
    )?;
    if insights.0 != 200
        || !insights.1.contains("\\\"available\\\":true")
        || !insights.1.contains("\\\"path\\\":\\\"/\\\"")
        || !insights.1.contains("\\\"status\\\":200")
    {
        return Err(format!(
            "get_request_insights omitted the live root request: {}",
            insights.1
        ));
    }
    let audit = fs::read_to_string(project.join(".ayas/agent/audit.jsonl"))
        .map_err(|err| err.to_string())?;
    if !audit.contains("\"tool\":\"get_routes\"") {
        return Err("audit did not record get_routes".into());
    }
    if post(
        endpoint,
        "",
        None,
        r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
    )?
    .0 != 401
    {
        return Err("missing bearer was not rejected".into());
    }
    if post(
        endpoint,
        &token,
        Some("http://evil.example"),
        r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
    )?
    .0 != 403
    {
        return Err("bad Origin was not rejected".into());
    }
    Ok("mcp: initialize, tools/list, get_routes, mcp insights ok, audit ok".into())
}

/// Calls `get_errors` and returns response text while a build overlay is active.
pub fn call_get_errors_text(project: &Path, _addr: SocketAddr) -> Result<String, String> {
    let lock: serde_json::Value = serde_json::from_slice(
        &fs::read(project.join(".ayas/dev/lock")).map_err(|err| err.to_string())?,
    )
    .map_err(|err| err.to_string())?;
    let port = lock["mcp_port"].as_u64().ok_or("lock has no mcp_port")? as u16;
    let token =
        fs::read_to_string(project.join(".ayas/agent/token")).map_err(|err| err.to_string())?;
    let response = post(
        format!("127.0.0.1:{port}")
            .parse()
            .map_err(|err: std::net::AddrParseError| err.to_string())?,
        token.trim(),
        None,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_errors","arguments":{}}}"#,
    )?;
    if response.0 != 200 {
        return Err(format!("get_errors returned {}", response.0));
    }
    Ok(response.1)
}

fn post(
    addr: SocketAddr,
    token: &str,
    origin: Option<&str>,
    body: &str,
) -> Result<(u16, String), String> {
    let mut stream =
        TcpStream::connect_timeout(&addr, Duration::from_secs(2)).map_err(|err| err.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .map_err(|err| err.to_string())?;
    let origin = origin
        .map(|value| format!("Origin: {value}\r\n"))
        .unwrap_or_default();
    write!(stream, "POST /__ayas/mcp HTTP/1.1\r\nHost: {addr}\r\nAuthorization: Bearer {token}\r\n{origin}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).map_err(|err| err.to_string())?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|err| err.to_string())?;
    let text = String::from_utf8_lossy(&raw);
    let (headers, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status = headers
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    Ok((status, body.to_owned()))
}
