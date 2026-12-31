//! Integration coverage for the development agent provider and HMR MCP mount.
#![allow(clippy::expect_used, clippy::unwrap_used, clippy::too_many_lines)]

use std::collections::VecDeque;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::atomic::AtomicU16;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ayas_dev::agent_provider::{DevAgentProvider, ProviderContext};
use ayas_dev::config::{BudgetConfig, Config};
use ayas_dev::diagnostics::Diagnostic;
use ayas_dev::hmr::{HmrHandle, HmrStatus};
use ayas_mcp::provider::AgentProvider;
use serde_json::{Value, json};

struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "ayas-dev-agent-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
fn config() -> Config {
    Config {
        name: "demo".into(),
        app_dir: "app".into(),
        css: "theme.css".into(),
        dev_host: "127.0.0.1".into(),
        dev_port: 3030,
        debounce_ms: 80,
        budget: BudgetConfig::default(),
    }
}
fn provider_with_css(
    root: PathBuf,
    css: &str,
    logs: Arc<Mutex<VecDeque<String>>>,
    status: Arc<Mutex<HmrStatus>>,
) -> DevAgentProvider {
    let mut config = config();
    config.css = css.into();
    DevAgentProvider::new(ProviderContext {
        root,
        config,
        host: "127.0.0.1".into(),
        port: 3030,
        hmr_port: Arc::new(AtomicU16::new(4321)),
        logs,
        status,
    })
}

fn provider(
    root: PathBuf,
    logs: Arc<Mutex<VecDeque<String>>>,
    status: Arc<Mutex<HmrStatus>>,
) -> DevAgentProvider {
    provider_with_css(root, "theme.css", logs, status)
}
fn call(provider: &DevAgentProvider, name: &str, args: Value) -> Value {
    provider.call(name, &args).unwrap()
}

#[test]
fn provider_reads_routes_controller_tokens_logs_and_status() {
    let root = Temp::new();
    for (path, source) in [
        ("app/page.rs", "pub fn home() {}"),
        ("app/about/page.rs", "pub fn about() {}"),
        ("app/api/health/route.rs", "pub fn health() {}"),
        (
            "app/_controllers/todos.rs",
            "#[controller(\"/api/todos\")] pub struct Todos;",
        ),
        (
            "theme.css",
            ":root {\n  --brand: #123456;\n  --space: 8px;\n}",
        ),
    ] {
        let file = root.0.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, source).unwrap();
    }
    let logs = Arc::new(Mutex::new(VecDeque::from([
        "old".to_owned(),
        "new".to_owned(),
    ])));
    let diagnostic = Diagnostic {
        level: "error".into(),
        code: None,
        message: "broken".into(),
        file: Some("app/page.rs".into()),
        line: Some(1),
        column: Some(1),
        snippet: None,
        rendered: "broken".into(),
    };
    let status = Arc::new(Mutex::new(HmrStatus {
        state: "error".into(),
        errors: vec![diagnostic],
        warnings: Vec::new(),
    }));
    let provider = provider(root.0.clone(), logs, status);
    let routes = call(&provider, "get_routes", json!({}));
    for path in ["/", "/about", "/api/health", "/api/todos"] {
        assert!(
            routes
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| entry["path"] == path),
            "missing {path}: {routes}"
        );
    }
    assert!(
        routes
            .as_array()
            .unwrap()
            .iter()
            .any(|entry| entry["kind"] == "controller")
    );
    let tokens = call(&provider, "get_design_tokens", json!({}));
    assert_eq!(tokens["brand"], "#123456");
    assert_eq!(tokens["space"], "8px");
    assert_eq!(call(&provider, "get_logs", json!({})), "old\nnew");
    assert_eq!(
        call(&provider, "get_errors", json!({}))[0]["message"],
        "broken"
    );
}

#[test]
fn configured_css_path_is_used_and_missing_file_returns_empty_object() {
    let root = Temp::new();
    std::fs::write(root.0.join("tokens.css"), ":root {\n --custom: teal;\n}").unwrap();
    let logs = Arc::new(Mutex::new(VecDeque::new()));
    let status = Arc::new(Mutex::new(HmrStatus {
        state: "ok".into(),
        errors: Vec::new(),
        warnings: Vec::new(),
    }));
    let custom = provider_with_css(
        root.0.clone(),
        "tokens.css",
        Arc::clone(&logs),
        Arc::clone(&status),
    );
    assert_eq!(
        call(&custom, "get_design_tokens", json!({}))["custom"],
        "teal"
    );
    let missing = provider_with_css(root.0.clone(), "missing.css", logs, status);
    assert_eq!(call(&missing, "get_design_tokens", json!({})), json!({}));
}

struct Stub;
impl AgentProvider for Stub {
    fn call(&self, _: &str, _: &Value) -> Result<Value, String> {
        Ok(json!({"ok":true}))
    }
}
fn http(addr: u16, token: Option<&str>, body: &str) -> (u16, String) {
    let mut stream = TcpStream::connect_timeout(
        &format!("127.0.0.1:{addr}").parse().unwrap(),
        Duration::from_secs(2),
    )
    .unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .unwrap();
    let auth = token
        .map(|value| format!("Authorization: Bearer {value}\r\n"))
        .unwrap_or_default();
    write!(stream, "POST /__ayas/mcp HTTP/1.1\r\nHost: 127.0.0.1:{addr}\r\n{auth}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
    let mut response = Vec::new();
    stream.read_to_end(&mut response).unwrap();
    let text = String::from_utf8_lossy(&response);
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
    (status, body.to_owned())
}

#[test]
fn hmr_agent_mount_requires_token_and_serves_initialize() {
    let root = Temp::new();
    let token = ayas_mcp::token::write_token(&root.0).unwrap();
    let logs = Arc::new(Mutex::new(VecDeque::new()));
    let handle = HmrHandle::start_with_agent(root.0.clone(), logs, |_| Arc::new(Stub)).unwrap();
    let no_auth = http(
        handle.port(),
        None,
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
    );
    assert_eq!(no_auth.0, 401);
    let authorized = http(
        handle.port(),
        Some(&token),
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
    );
    assert_eq!(authorized.0, 200);
    assert_eq!(
        serde_json::from_str::<Value>(&authorized.1).unwrap()["result"]["serverInfo"]["name"],
        "ayas-dev"
    );
}

#[test]
fn request_insights_fetches_live_json_and_reports_unavailable_port() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = Vec::new();
        let mut byte = [0; 1];
        while !request.ends_with(b"\r\n\r\n") {
            stream.read_exact(&mut byte).unwrap();
            request.push(byte[0]);
        }
        let body =
            r#"{"entries":[{"method":"GET","path":"/","status":200}],"capacity":200,"count":1}"#;
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    });
    let logs = Arc::new(Mutex::new(VecDeque::new()));
    let status = Arc::new(Mutex::new(HmrStatus {
        state: "ok".into(),
        errors: Vec::new(),
        warnings: Vec::new(),
    }));
    let app_root = Temp::new();
    let provider = DevAgentProvider::new(ProviderContext {
        root: app_root.0.clone(),
        config: config(),
        host: "127.0.0.1".into(),
        port,
        hmr_port: Arc::new(AtomicU16::new(4321)),
        logs: Arc::clone(&logs),
        status: Arc::clone(&status),
    });
    let result = call(&provider, "get_request_insights", json!({}));
    server.join().unwrap();
    assert_eq!(result["available"], true);
    assert_eq!(result["entries"][0]["path"], "/");
    assert_eq!(result["capacity"], 200);

    let unavailable_root = Temp::new();
    let unavailable = provider_with_css(unavailable_root.0.clone(), "theme.css", logs, status);
    assert_eq!(
        call(&unavailable, "get_request_insights", json!({}))["available"],
        false
    );
}
