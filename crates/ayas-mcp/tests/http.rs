//! Raw HTTP integration coverage for the authenticated MCP endpoint.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ayas_mcp::{audit, http, provider::AgentProvider, token};
use serde_json::{Value, json};

struct StubProvider;
impl AgentProvider for StubProvider {
    fn call(&self, tool: &str, args: &Value) -> Result<Value, String> {
        if tool == "fail_tool" || args["fail"] == true {
            return Err("provider failed".into());
        }
        Ok(json!({"tool":tool,"arguments":args}))
    }
}

struct Fixture {
    root: PathBuf,
    token: String,
    addr: SocketAddr,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    thread: Option<std::thread::JoinHandle<()>>,
}
impl Fixture {
    fn start() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "ayas-mcp-http-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&root).unwrap();
        let token = token::write_token(&root).unwrap();
        let (ready_tx, ready_rx) = mpsc::channel();
        let (stop_tx, stop_rx) = tokio::sync::oneshot::channel();
        let server_root = root.clone();
        let thread = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            runtime.block_on(async move {
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                ready_tx.send(listener.local_addr().unwrap()).unwrap();
                let app = http::router(Arc::new(StubProvider), server_root);
                axum::serve(listener, app)
                    .with_graceful_shutdown(async {
                        let _ = stop_rx.await;
                    })
                    .await
                    .unwrap();
            });
        });
        let addr = ready_rx.recv().unwrap();
        Self {
            root,
            token,
            addr,
            stop: Some(stop_tx),
            thread: Some(thread),
        }
    }

    fn post(
        &self,
        authorization: Option<&str>,
        host: &str,
        origin: Option<&str>,
        body: &str,
    ) -> Reply {
        let mut stream = TcpStream::connect(self.addr).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let auth = authorization
            .map(|value| format!("Authorization: {value}\r\n"))
            .unwrap_or_default();
        let origin = origin
            .map(|value| format!("Origin: {value}\r\n"))
            .unwrap_or_default();
        write!(stream, "POST /__ayas/mcp HTTP/1.1\r\nHost: {host}\r\n{auth}{origin}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        let mut raw = Vec::new();
        stream.read_to_end(&mut raw).unwrap();
        let text = String::from_utf8_lossy(&raw);
        let (headers, body) = text.split_once("\r\n\r\n").unwrap();
        let status = headers
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        let headers = headers
            .lines()
            .skip(1)
            .map(str::to_ascii_lowercase)
            .collect::<Vec<_>>();
        Reply {
            status,
            headers,
            body: body.to_owned(),
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(thread) = self.thread.take() {
            thread.join().unwrap();
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}
struct Reply {
    status: u16,
    headers: Vec<String>,
    body: String,
}
impl Reply {
    fn no_cors(&self) {
        assert!(
            !self
                .headers
                .iter()
                .any(|header| header.starts_with("access-control-"))
        );
    }
}
fn request(fixture: &Fixture, body: &str) -> Reply {
    fixture.post(
        Some(&format!("Bearer {}", fixture.token)),
        &fixture.addr.to_string(),
        None,
        body,
    )
}

#[test]
fn initializes_and_lists_all_read_only_tools() {
    let fixture = Fixture::start();
    let init = request(
        &fixture,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
    );
    assert_eq!(init.status, 200);
    assert_eq!(
        serde_json::from_str::<Value>(&init.body).unwrap()["result"]["serverInfo"]["name"],
        "ayas-dev"
    );
    init.no_cors();
    let list = request(
        &fixture,
        r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#,
    );
    let value: Value = serde_json::from_str(&list.body).unwrap();
    let tools = value["result"]["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 10);
    assert!(tools.iter().any(|tool| tool["name"] == "get_errors"));
    assert!(tools.iter().any(|tool| tool["name"] == "get_routes"));
    list.no_cors();
}

#[test]
fn tool_success_and_provider_error_are_audited() {
    let fixture = Fixture::start();
    let ok = request(
        &fixture,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"get_routes","arguments":{"route":"/"}}}"#,
    );
    let value: Value = serde_json::from_str(&ok.body).unwrap();
    assert_eq!(value["result"]["isError"], false);
    assert!(
        value["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("get_routes")
    );
    let error = request(
        &fixture,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"get_errors","arguments":{"fail":true}}}"#,
    );
    assert_eq!(
        serde_json::from_str::<Value>(&error.body).unwrap()["result"]["isError"],
        true
    );
    let rows = audit::read_lines(&fixture.root);
    assert_eq!(rows.len(), 2);
    let first: Value = serde_json::from_str(&rows[0]).unwrap();
    let second: Value = serde_json::from_str(&rows[1]).unwrap();
    assert_audit_row(&first, "get_routes", "ok");
    assert_audit_row(&second, "get_errors", "error");
}

fn assert_audit_row(row: &Value, tool: &str, status: &str) {
    assert_eq!(row["tool"], tool);
    assert_eq!(row["status"], status);
    assert_eq!(row["args_hash"].as_str().unwrap().len(), 64);
    assert!(row["duration_ms"].is_u64());
    assert!(row["time"].is_u64());
}

#[test]
fn reports_rpc_errors_and_accepts_notifications() {
    let fixture = Fixture::start();
    let unknown = request(&fixture, r#"{"jsonrpc":"2.0","id":1,"method":"unknown"}"#);
    assert_eq!(
        serde_json::from_str::<Value>(&unknown.body).unwrap()["error"]["code"],
        -32601
    );
    let invalid = request(&fixture, "{");
    assert_eq!(
        serde_json::from_str::<Value>(&invalid.body).unwrap()["error"]["code"],
        -32700
    );
    let notification = request(
        &fixture,
        r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
    );
    assert_eq!(notification.status, 202);
    assert!(notification.body.is_empty());
    for response in [unknown, invalid, notification] {
        response.no_cors();
    }
}

#[test]
fn validates_exact_loopback_hosts_and_origins() {
    let fixture = Fixture::start();
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    for host in [
        "localhost",
        "localhost:8080",
        "127.0.0.1:8080",
        "[::1]:8080",
        "::1",
    ] {
        let response = fixture.post(Some(&format!("Bearer {}", fixture.token)), host, None, body);
        assert_eq!(response.status, 200, "host {host}");
    }
    for host in [
        "",
        "localhost.evil.com",
        "127.0.0.1.evil.com",
        "[::1]evil",
        "localhost:bad",
    ] {
        let response = fixture.post(Some(&format!("Bearer {}", fixture.token)), host, None, body);
        assert_eq!(response.status, 403, "host {host}");
    }
    for origin in [
        "http://localhost",
        "http://127.0.0.1:8080",
        "http://[::1]:8080",
    ] {
        let response = fixture.post(
            Some(&format!("Bearer {}", fixture.token)),
            "localhost",
            Some(origin),
            body,
        );
        assert_eq!(response.status, 200, "origin {origin}");
    }
    for origin in [
        "http://localhost.evil.com",
        "null",
        "file:///tmp/x",
        "https://localhost",
        "http://localhost/path",
    ] {
        let response = fixture.post(
            Some(&format!("Bearer {}", fixture.token)),
            "localhost",
            Some(origin),
            body,
        );
        assert_eq!(response.status, 403, "origin {origin}");
    }
}

#[test]
fn token_removal_and_rotation_apply_on_the_next_request() {
    let fixture = Fixture::start();
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#;
    assert_eq!(request(&fixture, body).status, 200);
    token::remove_token(&fixture.root).unwrap();
    assert_eq!(
        fixture
            .post(
                Some(&format!("Bearer {}", fixture.token)),
                &fixture.addr.to_string(),
                None,
                body
            )
            .status,
        401
    );
    let new_token = token::write_token(&fixture.root).unwrap();
    assert_eq!(
        fixture
            .post(
                Some(&format!("Bearer {}", fixture.token)),
                &fixture.addr.to_string(),
                None,
                body
            )
            .status,
        401
    );
    assert_eq!(
        fixture
            .post(
                Some(&format!("Bearer {new_token}")),
                &fixture.addr.to_string(),
                None,
                body
            )
            .status,
        200
    );
}

#[test]
fn rejects_oversized_and_non_object_requests() {
    let fixture = Fixture::start();
    let oversized = format!("{} ", "x".repeat(1_048_576));
    assert_eq!(request(&fixture, &oversized).status, 413);
    for body in ["[]", "\"text\"", "7"] {
        let response = request(&fixture, body);
        assert_eq!(
            serde_json::from_str::<Value>(&response.body).unwrap()["error"]["code"],
            -32600
        );
    }
    let malformed = request(&fixture, "{");
    assert_eq!(
        serde_json::from_str::<Value>(&malformed.body).unwrap()["error"]["code"],
        -32700
    );
}

#[test]
fn audit_write_failure_does_not_fail_tool_call() {
    let fixture = Fixture::start();
    let audit_dir = fixture.root.join(".ayas/agent/audit.jsonl");
    std::fs::create_dir_all(audit_dir.parent().unwrap()).unwrap();
    std::fs::create_dir(&audit_dir).unwrap();
    let response = request(
        &fixture,
        r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"get_routes"}}"#,
    );
    assert_eq!(response.status, 200);
    assert_eq!(
        serde_json::from_str::<Value>(&response.body).unwrap()["result"]["isError"],
        false
    );
}

#[test]
fn rejects_missing_wrong_bearer_host_and_origin() {
    let fixture = Fixture::start();
    for authorization in [None, Some("Bearer wrong")] {
        let response = fixture.post(
            authorization,
            &fixture.addr.to_string(),
            None,
            r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
        );
        assert_eq!(response.status, 401);
        response.no_cors();
    }
    let body = format!("{{\"payload\":\"{}\"}}", "x".repeat(64 * 1024));
    let unauthorized = fixture.post(Some("Bearer wrong"), &fixture.addr.to_string(), None, &body);
    assert_eq!(unauthorized.status, 401);
    let host = fixture.post(
        Some(&format!("Bearer {}", fixture.token)),
        "evil.example",
        None,
        r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
    );
    assert_eq!(host.status, 403);
    host.no_cors();
    let origin = fixture.post(
        Some(&format!("Bearer {}", fixture.token)),
        &fixture.addr.to_string(),
        Some("http://evil.example"),
        r#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#,
    );
    assert_eq!(origin.status, 403);
    origin.no_cors();
}
