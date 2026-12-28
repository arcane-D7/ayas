//! CLI smoke checks for stdio MCP and bundled documentation.

use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

/// Validates the HTTP and stdio MCP clients while development is active.
pub fn verify_mcp(
    root: &Path,
    project: &Path,
    addr: std::net::SocketAddr,
) -> Result<String, String> {
    let http = crate::smoke_mcp::verify_mcp(project, addr)?;
    let stdio = verify_mcp_stdio(root, project)?;
    Ok(format!("{http}; {stdio}"))
}

/// Exercises the stdio bridge against a running dev server.
pub fn verify_mcp_stdio(root: &Path, project: &Path) -> Result<String, String> {
    let mut child = Command::new(root.join("target/debug/ayas"))
        .arg("mcp")
        .current_dir(project)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|err| err.to_string())?;
    let (sender, receiver) = mpsc::channel();
    let stdout = child.stdout.take().ok_or("MCP stdout was not piped")?;
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    let requests = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"ayas_index"}}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"ayas_call","arguments":{"tool":"get_routes","arguments":{}}}}"#,
    ];
    let result = exchange(&mut child, &receiver, &requests);
    let _ = child.kill();
    let _ = child.wait();
    result?;
    Ok("mcp stdio: index + forwarded get_routes ok".into())
}

fn exchange(
    child: &mut std::process::Child,
    receiver: &mpsc::Receiver<Result<String, std::io::Error>>,
    requests: &[&str],
) -> Result<(), String> {
    let stdin = child.stdin.as_mut().ok_or("MCP stdin was not piped")?;
    for request in requests {
        writeln!(stdin, "{request}").map_err(|err| err.to_string())?;
        stdin.flush().map_err(|err| err.to_string())?;
        let line = receiver
            .recv_timeout(Duration::from_secs(15))
            .map_err(|err| format!("MCP response timeout: {err}"))?
            .map_err(|err| err.to_string())?;
        validate_response(request, &line)?;
    }
    Ok(())
}

fn validate_response(request: &str, line: &str) -> Result<(), String> {
    let request: serde_json::Value =
        serde_json::from_str(request).map_err(|err| err.to_string())?;
    let response: serde_json::Value =
        serde_json::from_str(line).map_err(|err| format!("invalid MCP response: {err}"))?;
    let id = request["id"].as_i64().ok_or("request id missing")?;
    if response["id"].as_i64() != Some(id) {
        return Err(format!("response id mismatch for {id}"));
    }
    match id {
        1 if response
            .pointer("/result/serverInfo/name")
            .and_then(serde_json::Value::as_str)
            != Some("ayas-mcp") =>
        {
            Err("initialize omitted ayas-mcp serverInfo".into())
        }
        2 if !["ayas_index", "ayas_call", "ayas_docs"]
            .iter()
            .all(|name| response.to_string().contains(name)) =>
        {
            Err("tools/list omitted local tools".into())
        }
        3 if !response
            .pointer("/result/content/0/text")
            .and_then(serde_json::Value::as_str)
            .is_some_and(|text| text.contains("\"dev_running\":true")) =>
        {
            Err("ayas_index did not report the running dev server".into())
        }
        4 if response
            .pointer("/result/isError")
            .and_then(serde_json::Value::as_bool)
            != Some(false)
            || !response
                .pointer("/result/content/0/text")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|text| text.contains("/")) =>
        {
            Err("forwarded get_routes omitted a route path".into())
        }
        _ => Ok(()),
    }
}

/// Checks that agent initialization and bundled docs work from the CLI.
pub fn verify_agent_cli(root: &Path, project: &Path) -> Result<String, String> {
    let ayas = root.join("target/debug/ayas");
    let init = Command::new(&ayas)
        .args(["agent", "init"])
        .current_dir(project)
        .output()
        .map_err(|err| err.to_string())?;
    if !init.status.success() {
        return Err(format!(
            "ayas agent init failed: {}",
            String::from_utf8_lossy(&init.stderr)
        ));
    }
    let agents =
        std::fs::read_to_string(project.join("AGENTS.md")).map_err(|err| err.to_string())?;
    let config =
        std::fs::read_to_string(project.join(".mcp.json")).map_err(|err| err.to_string())?;
    if !agents.contains("<!-- BEGIN:ayas-agent-rules -->")
        || !agents.contains("<!-- END:ayas-agent-rules -->")
    {
        return Err("AGENTS.md managed markers are missing".into());
    }
    if !config.contains("\"ayas\"") || !config.contains("\"mcp\"") {
        return Err(".mcp.json ayas MCP command is missing".into());
    }
    let docs = Command::new(ayas)
        .args(["docs", "overview"])
        .current_dir(project)
        .output()
        .map_err(|err| err.to_string())?;
    let text = String::from_utf8_lossy(&docs.stdout);
    if !docs.status.success() || !text.contains("# Ayas overview") {
        return Err("ayas docs overview failed or returned no heading".into());
    }
    Ok("agent init + docs ok".into())
}
