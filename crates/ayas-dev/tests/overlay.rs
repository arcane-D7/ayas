//! Integration coverage for the public error overlay server.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::time::Duration;

use ayas_dev::diagnostics::Diagnostic;
use ayas_dev::overlay::{OverlayServer, render_overlay_page};

fn sample() -> Diagnostic {
    Diagnostic {
        level: "error".into(),
        code: Some("E0308".into()),
        message: "<invalid>".into(),
        file: Some("app/page.rs".into()),
        line: Some(3),
        column: Some(7),
        snippet: Some("broken".into()),
        rendered: String::new(),
    }
}

#[test]
fn renders_safe_diagnostic_and_hmr_url() {
    let page = render_overlay_page(&[sample()], Some("http://127.0.0.1:9000"));
    assert!(page.contains("Ayas build error"));
    assert!(page.contains("app/page.rs:3:7"));
    assert!(page.contains("&lt;invalid&gt;"));
    assert!(page.contains("/__ayas/hmr.js"));
}

#[test]
fn overlay_get_responds_and_stop_releases_port() {
    let reserved = TcpListener::bind("127.0.0.1:0").expect("reserve port");
    let port = reserved.local_addr().expect("address").port();
    drop(reserved);
    let server =
        OverlayServer::start("127.0.0.1", port, vec![sample()], None).expect("start server");
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .expect("timeout");
    stream
        .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .expect("request");
    let mut reply = String::new();
    stream.read_to_string(&mut reply).expect("read response");
    assert!(reply.contains("200 OK") && reply.contains("Ayas build error"));
    server.stop();
    assert!(TcpListener::bind(("127.0.0.1", port)).is_ok());
}
