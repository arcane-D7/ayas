//! End-to-end HMR and CSS hot-swap checks for the hello CLI scenario.

use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

/// Verifies HMR injection, client serving and a CSS hot-swap round trip.
pub fn verify_hmr(project: &Path, addr: SocketAddr) -> Result<String, String> {
    let lock_path = project.join(".ayas/dev/lock");
    let lock_text = fs::read_to_string(&lock_path)
        .map_err(|err| format!("read {}: {err}", lock_path.display()))?;
    let lock: serde_json::Value =
        serde_json::from_str(&lock_text).map_err(|err| format!("parse dev lock: {err}"))?;
    let port = lock
        .get("hmr_port")
        .and_then(serde_json::Value::as_u64)
        .filter(|port| *port > 0)
        .ok_or_else(|| "dev lock has no nonzero hmr_port".to_owned())?;
    let (_, page) = get(addr, "/")?;
    if !page.contains(&format!(":{port}/__ayas/hmr.js")) {
        return Err("page is missing the injected HMR client URL".to_owned());
    }
    let hmr_addr: SocketAddr = format!("127.0.0.1:{port}")
        .parse()
        .map_err(|err| format!("invalid hmr_port: {err}"))?;
    let (status, script) = get(hmr_addr, "/__ayas/hmr.js")?;
    if status != 200 || !script.contains("WebSocket") {
        return Err(format!("HMR client check failed: HTTP {status}"));
    }
    css_round_trip(project, addr)
}

fn css_round_trip(project: &Path, addr: SocketAddr) -> Result<String, String> {
    let theme_path = project.join("theme.css");
    let theme = fs::read_to_string(&theme_path).map_err(|err| format!("read theme.css: {err}"))?;
    let original = "oklch(0.55 0.18 250)";
    let expected = "oklch(0.61 0.17 241)";
    if !theme.contains(original) {
        return Err("hello theme.css probe token was not found".to_owned());
    }
    let changed = theme.replacen(original, expected, 1);
    fs::write(&theme_path, changed).map_err(|err| format!("write theme.css: {err}"))?;
    let started = Instant::now();
    let deadline = started + Duration::from_secs(2);
    loop {
        thread::sleep(Duration::from_millis(10));
        let (_, css) = get(addr, "/style.css")?;
        if css
            .to_ascii_lowercase()
            .contains(&expected.to_ascii_lowercase())
        {
            break;
        }
        if Instant::now() >= deadline {
            return Err("CSS hot-swap timed out after 2 seconds".to_owned());
        }
    }
    let elapsed = started.elapsed();
    let millis = elapsed.as_millis();
    if elapsed >= Duration::from_millis(1000) {
        return Err(format!(
            "CSS hot-swap took {millis} ms, expected under 1000 ms"
        ));
    }
    Ok(format!("css hmr round trip: {millis} ms"))
}

fn get(addr: SocketAddr, path: &str) -> Result<(u16, String), String> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(500))
        .map_err(|err| format!("connect {addr}: {err}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|err| format!("set read timeout: {err}"))?;
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
    )
    .map_err(|err| format!("write request: {err}"))?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|err| format!("read response: {err}"))?;
    let response = String::from_utf8_lossy(&raw);
    let (head, body) = response
        .split_once("\r\n\r\n")
        .ok_or_else(|| "malformed HTTP response".to_owned())?;
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse().ok())
        .ok_or_else(|| "missing HTTP status".to_owned())?;
    Ok((status, body.to_owned()))
}
