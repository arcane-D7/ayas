//! Break/fix coverage for the development error overlay.

use std::fs;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

/// Forces a compiler error, observes the overlay, restores the page and observes recovery.
pub fn verify_overlay(project: &Path, addr: SocketAddr) -> Result<String, String> {
    let path = project.join("app/page.rs");
    let original = fs::read_to_string(&path).map_err(|err| format!("read app/page.rs: {err}"))?;
    fs::write(&path, format!("{original}\nfn broken( {{\n"))
        .map_err(|err| format!("break app/page.rs: {err}"))?;
    let overlay = wait_for(addr, Duration::from_secs(15), |status, body| {
        status == 200 && body.contains("Ayas build error") && mentions_page(body)
    });
    let mcp_errors = crate::smoke_mcp::call_get_errors_text(project, addr);
    let restore = fs::write(&path, &original).map_err(|err| format!("restore app/page.rs: {err}"));
    restore?;
    let overlay_ms = overlay?;
    let fixed = wait_for(addr, Duration::from_secs(25), |status, body| {
        status == 200 && body.contains("Hello, Ayas") && !body.contains("Ayas build error")
    });
    let fixed_ms = fixed?;
    let mcp_errors = mcp_errors?;
    if !mentions_page(&mcp_errors) {
        return Err(format!("MCP get_errors omitted app/page.rs: {mcp_errors}"));
    }
    Ok(format!(
        "overlay shown in {overlay_ms} ms; app restored in {fixed_ms} ms; mcp get_errors ok"
    ))
}

fn normalize_paths(text: &str) -> String {
    let mut normalized = String::with_capacity(text.len());
    let mut in_backslashes = false;
    for ch in text.chars() {
        if ch == '\\' {
            if !in_backslashes {
                normalized.push('/');
                in_backslashes = true;
            }
        } else {
            normalized.push(ch);
            in_backslashes = false;
        }
    }
    normalized
}

fn mentions_page(text: &str) -> bool {
    normalize_paths(text).contains("app/page.rs")
}

fn wait_for(
    addr: SocketAddr,
    timeout: Duration,
    matches: impl Fn(u16, &str) -> bool,
) -> Result<u128, String> {
    let started = Instant::now();
    let mut last = "no HTTP response".to_owned();
    while started.elapsed() < timeout {
        if let Ok((status, body)) = http_get(addr) {
            last = format!("status {status}, body {}", preview(&body));
            if matches(status, &body) {
                return Ok(started.elapsed().as_millis());
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    Err(format!(
        "overlay transition timed out; last response: {last}"
    ))
}

fn preview(body: &str) -> String {
    let short: String = body.chars().take(200).collect();
    format!("{short:?}")
}

fn http_get(addr: SocketAddr) -> Result<(u16, String), String> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(300))
        .map_err(|err| err.to_string())?;
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .map_err(|err| err.to_string())?;
    write!(
        stream,
        "GET / HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n"
    )
    .map_err(|err| err.to_string())?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|err| err.to_string())?;
    let reply = String::from_utf8_lossy(&raw);
    let (head, body) = reply.split_once("\r\n\r\n").unwrap_or((&reply, ""));
    let status = head
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|code| code.parse().ok())
        .unwrap_or(0);
    Ok((status, body.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::mentions_page;

    #[test]
    fn mentions_page_normalizes_backslash_runs() {
        assert!(mentions_page("error in app/page.rs"));
        assert!(mentions_page(r"error in app\page.rs"));
        assert!(mentions_page(r"error in app\\page.rs"));
        assert!(mentions_page(r"error in app\\\\page.rs"));
        assert!(!mentions_page(r"error in app\\\\other.rs"));
    }
}
